"""
pytest tests for api/domain.py
Run: pytest tests/test_domain.py -v
All DNS calls are mocked — no network required.
"""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'api'))

from unittest.mock import patch, MagicMock
import pytest
import dns.resolver

# ------------------------------------------------------------------
# Import the module under test after sys.path is set
# ------------------------------------------------------------------
import domain as dom


# ------------------------------------------------------------------
# Helpers
# ------------------------------------------------------------------
def _dns_answer(records):
    """Return a mock dns.resolver.Answer-like list."""
    class _Rec:
        def __init__(self, v): self._v = v
        def to_text(self): return self._v
        def __str__(self): return self._v
    return [_Rec(r) for r in records]

def _dns_mx_answer(exchanges):
    class _MXRec:
        def __init__(self, e): self.exchange = e
    return [_MXRec(e) for e in exchanges]


# ------------------------------------------------------------------
# _is_safe_ip
# ------------------------------------------------------------------
class TestIsSafeIp:
    def test_public_ipv4_safe(self):
        assert dom._is_safe_ip('8.8.8.8') is True

    def test_loopback_blocked(self):
        assert dom._is_safe_ip('127.0.0.1') is False

    def test_private_10_blocked(self):
        assert dom._is_safe_ip('10.0.0.1') is False

    def test_private_172_blocked(self):
        assert dom._is_safe_ip('172.16.0.1') is False

    def test_private_192_168_blocked(self):
        assert dom._is_safe_ip('192.168.1.1') is False

    def test_link_local_blocked(self):
        assert dom._is_safe_ip('169.254.0.1') is False

    def test_ipv6_loopback_blocked(self):
        assert dom._is_safe_ip('::1') is False

    def test_ipv6_public_safe(self):
        assert dom._is_safe_ip('2606:4700:4700::1111') is True

    def test_bad_string_not_safe(self):
        assert dom._is_safe_ip('not_an_ip') is False


# ------------------------------------------------------------------
# _tld_check
# ------------------------------------------------------------------
class TestTldCheck:
    def test_found_returns_registered(self):
        with patch('dns.resolver.resolve') as mock_res:
            mock_res.return_value = _dns_answer(['1.2.3.4'])
            assert dom._tld_check('example', '.com') == 'registered'

    def test_nxdomain_returns_no_dns(self):
        with patch('dns.resolver.resolve', side_effect=dns.resolver.NXDOMAIN):
            assert dom._tld_check('example', '.net') == 'no_dns'

    def test_no_answer_returns_unknown(self):
        with patch('dns.resolver.resolve', side_effect=dns.resolver.NoAnswer):
            assert dom._tld_check('example', '.org') == 'unknown'

    def test_timeout_returns_unknown(self):
        with patch('dns.resolver.resolve', side_effect=dns.resolver.Timeout):
            assert dom._tld_check('example', '.io') == 'unknown'

    def test_generic_exception_returns_unknown(self):
        with patch('dns.resolver.resolve', side_effect=Exception('boom')):
            assert dom._tld_check('example', '.dev') == 'unknown'

    def test_no_dns_module_returns_unknown(self):
        """When dnspython is unavailable, should return 'unknown' not crash."""
        orig = dom.HAS_DNS
        try:
            dom.HAS_DNS = False
            assert dom._tld_check('example', '.com') == 'unknown'
        finally:
            dom.HAS_DNS = orig


# ------------------------------------------------------------------
# scan_domain — private IP blocked
# ------------------------------------------------------------------
class TestScanDomainPrivateIp:
    def test_blocked_private_a(self):
        with patch.object(dom, '_resolve_a', return_value=['192.168.1.1']), \
             patch.object(dom, '_resolve_aaaa', return_value=[]):
            result = dom.scan_domain('internal.example.com')
            assert result.get('error') == 'blocked'

    def test_blocked_loopback(self):
        with patch.object(dom, '_resolve_a', return_value=['127.0.0.1']), \
             patch.object(dom, '_resolve_aaaa', return_value=[]):
            result = dom.scan_domain('localhost.example.com')
            assert result.get('error') == 'blocked'

    def test_blocked_private_aaaa(self):
        with patch.object(dom, '_resolve_a', return_value=[]), \
             patch.object(dom, '_resolve_aaaa', return_value=['::1']):
            result = dom.scan_domain('v6.example.com')
            assert result.get('error') == 'blocked'

    def test_blocked_host_literal(self):
        result = dom.scan_domain('localhost')
        assert result.get('error') == 'blocked'


# ------------------------------------------------------------------
# scan_domain — found domain (happy path)
# ------------------------------------------------------------------
class TestScanDomainFound:
    def _mock_scan(self, domain='example.com'):
        with patch.object(dom, '_resolve_a', return_value=['93.184.216.34']), \
             patch.object(dom, '_resolve_aaaa', return_value=[]), \
             patch.object(dom, '_dns_records', return_value={'A': ['93.184.216.34'], 'MX': ['mail.example.com']}), \
             patch.object(dom, '_rdap', return_value={'ldhName': 'EXAMPLE.COM'}), \
             patch.object(dom, '_ip_info', return_value={'country_name': 'US'}), \
             patch.object(dom, '_check_reachable', return_value=True), \
             patch.object(dom, '_tld_checks_parallel', return_value={'example.net': 'no_dns', 'example.org': 'registered'}):
            return dom.scan_domain(domain)

    def test_no_error(self):
        r = self._mock_scan()
        assert 'error' not in r

    def test_dns_records_present(self):
        r = self._mock_scan()
        assert 'A' in r['dns']

    def test_reachable(self):
        r = self._mock_scan()
        assert r['reachable'] is True

    def test_rdap_present(self):
        r = self._mock_scan()
        assert r['rdap'] is not None

    def test_tld_no_dns(self):
        r = self._mock_scan()
        assert r['tlds'].get('example.net') == 'no_dns'

    def test_tld_registered(self):
        r = self._mock_scan()
        assert r['tlds'].get('example.org') == 'registered'


# ------------------------------------------------------------------
# scan_domain — partial failures never crash the whole scan
# ------------------------------------------------------------------
class TestScanDomainPartialFailures:
    def test_rdap_failure_does_not_crash(self):
        with patch.object(dom, '_resolve_a', return_value=['93.184.216.34']), \
             patch.object(dom, '_resolve_aaaa', return_value=[]), \
             patch.object(dom, '_dns_records', return_value={'A': ['93.184.216.34']}), \
             patch.object(dom, '_rdap', side_effect=Exception('timeout')), \
             patch.object(dom, '_ip_info', return_value=None), \
             patch.object(dom, '_check_reachable', return_value=False), \
             patch.object(dom, '_tld_checks_parallel', return_value={}):
            r = dom.scan_domain('example.com')
            assert 'error' not in r
            assert r['rdap'] is None

    def test_tld_failure_does_not_crash(self):
        with patch.object(dom, '_resolve_a', return_value=['93.184.216.34']), \
             patch.object(dom, '_resolve_aaaa', return_value=[]), \
             patch.object(dom, '_dns_records', return_value={}), \
             patch.object(dom, '_rdap', return_value=None), \
             patch.object(dom, '_ip_info', return_value=None), \
             patch.object(dom, '_check_reachable', return_value=False), \
             patch.object(dom, '_tld_checks_parallel', side_effect=Exception('all dead')):
            r = dom.scan_domain('example.com')
            assert 'error' not in r
            assert r['tlds'] == {}

    def test_no_dns_sets_dns_error(self):
        with patch.object(dom, '_resolve_a', return_value=[]), \
             patch.object(dom, '_resolve_aaaa', return_value=[]), \
             patch.object(dom, '_dns_records', return_value={}), \
             patch.object(dom, '_rdap', return_value=None), \
             patch.object(dom, '_ip_info', return_value=None), \
             patch.object(dom, '_check_reachable', return_value=False), \
             patch.object(dom, '_tld_checks_parallel', return_value={}):
            r = dom.scan_domain('nonexistent.example.com')
            assert r.get('dns_error') is True
