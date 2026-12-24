from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse
import json, os, re, time
from collections import defaultdict

try:
    import phonenumbers
    from phonenumbers import NumberParseException, PhoneNumberType, geocoder, carrier
    HAS_PN = True
except ImportError:
    HAS_PN = False

_rate: dict = defaultdict(list)
RATE_LIMIT = 30
RATE_WINDOW = 60.0
_RATE_CLEANUP_INTERVAL = 300.0
_last_cleanup = [0.0]


def _check_rate(ip: str) -> bool:
    now = time.monotonic()
    if now - _last_cleanup[0] > _RATE_CLEANUP_INTERVAL:
        expired = [k for k, v in list(_rate.items())
                   if not any(now - t < RATE_WINDOW for t in v)]
        for k in expired:
            del _rate[k]
        _last_cleanup[0] = now
    window = [t for t in _rate[ip] if now - t < RATE_WINDOW]
    _rate[ip] = window
    if len(window) >= RATE_LIMIT:
        return False
    _rate[ip].append(now)
    return True

INDIA_MOBILE_RE = re.compile(r"^\+91[6-9]\d{9}$")

TYPE_LABELS = {
    PhoneNumberType.MOBILE: "Mobile",
    PhoneNumberType.FIXED_LINE: "Landline",
    PhoneNumberType.FIXED_LINE_OR_MOBILE: "Mobile / Landline",
    PhoneNumberType.TOLL_FREE: "Toll-Free",
    PhoneNumberType.PREMIUM_RATE: "Premium Rate",
    PhoneNumberType.SHARED_COST: "Shared Cost",
    PhoneNumberType.VOIP: "VoIP",
    PhoneNumberType.PERSONAL_NUMBER: "Personal Number",
    PhoneNumberType.PAGER: "Pager",
    PhoneNumberType.UAN: "Universal Access Number",
    PhoneNumberType.VOICEMAIL: "Voicemail",
} if HAS_PN else {}


def analyze_phone(raw: str) -> dict:
    if not HAS_PN:
        return {"error": "phonenumbers library not installed"}

    raw = raw.strip()
    if not raw.startswith("+"):
        raw = "+" + raw

    try:
        pn = phonenumbers.parse(raw)
    except NumberParseException as e:
        return {
            "valid": False,
            "format_text": "Invalid number",
            "e164": raw,
            "intl": raw,
            "national": raw,
            "line_type": None,
            "carrier_name": None,
            "country": None,
            "iso": None,
            "dial": None,
            "note": "Could not parse number: " + str(e),
        }

    is_valid = phonenumbers.is_valid_number(pn)
    is_possible = phonenumbers.is_possible_number(pn)

    e164 = phonenumbers.format_number(pn, phonenumbers.PhoneNumberFormat.E164)
    intl = phonenumbers.format_number(pn, phonenumbers.PhoneNumberFormat.INTERNATIONAL)
    national = phonenumbers.format_number(pn, phonenumbers.PhoneNumberFormat.NATIONAL)

    pn_type = phonenumbers.number_type(pn)
    line_type = TYPE_LABELS.get(pn_type)

    iso = phonenumbers.region_code_for_number(pn) or ""
    country_name = geocoder.country_name_for_number(pn, "en") or iso
    dial = "+" + str(pn.country_code)

    # Carrier (from static phonenumbers database — MNP portability not reflected)
    raw_carrier = None
    carrier_name = None
    carrier_source = None
    try:
        cn = carrier.name_for_number(pn, "en")
        if cn and cn.lower() not in ("", "unknown"):
            raw_carrier = cn
            carrier_source = "db"
    except Exception:
        pass

    # Geocoder for landlines and all numbers (city/region)
    geocode_location = None
    try:
        geo = geocoder.description_for_number(pn, "en")
        if geo and geo.strip():
            geocode_location = geo.strip()
    except Exception:
        pass

    # India mobile specific check
    india_mobile = bool(INDIA_MOBILE_RE.match(e164))

    # Never say "active" without a live lookup
    if is_valid:
        format_text = "Valid number format"
    elif is_possible:
        format_text = "Possibly valid format"
    else:
        format_text = "Invalid number"

    # Optional Twilio Lookup v2 (live MNP data)
    twilio_info = None
    twilio_sid = os.environ.get("TWILIO_ACCOUNT_SID", "")
    twilio_token = os.environ.get("TWILIO_AUTH_TOKEN", "")
    if twilio_sid and twilio_token and is_valid:
        try:
            import httpx
            with httpx.Client(timeout=8.0) as client:
                r = client.get(
                    f"https://lookups.twilio.com/v2/PhoneNumbers/{e164}?Fields=line_type_intelligence",
                    auth=(twilio_sid, twilio_token),
                )
                if r.status_code == 200:
                    td = r.json()
                    lti = td.get("line_type_intelligence") or {}
                    if lti.get("type"):
                        ttype = lti["type"].replace("_", " ").title()
                        line_type = ttype
                    if lti.get("carrier_name"):
                        raw_carrier = lti["carrier_name"]
                        carrier_source = "live"
                    twilio_info = {"mobile_country_code": lti.get("mobile_country_code"),
                                   "mobile_network_code": lti.get("mobile_network_code")}
        except Exception:
            pass

    # Format carrier string based on source
    if raw_carrier:
        if carrier_source == "live":
            carrier_name = f"{raw_carrier} (live lookup)"
        else:
            carrier_name = f"{raw_carrier} (original network, may have been ported)"

    return {
        "valid": is_valid,
        "format_text": format_text,
        "e164": e164,
        "intl": intl,
        "national": national,
        "line_type": line_type,
        "carrier_name": carrier_name,
        "country": country_name,
        "iso": iso,
        "dial": dial,
        "india_mobile": india_mobile,
        "geocode_location": geocode_location,
        "twilio": twilio_info,
        "registration": "not verified",
    }


class handler(BaseHTTPRequestHandler):
    def do_POST(self):
        ip = (self.headers.get("X-Forwarded-For") or self.client_address[0] or "").split(",")[0].strip()
        if not _check_rate(ip):
            self._send(429, {"error": "Too many requests"})
            return
        origin = self.headers.get("Origin", "")
        allowed = os.environ.get("ALLOWED_ORIGIN", "https://agamotto-osint.vercel.app")
        if origin and origin != allowed:
            self._send(403, {"error": "Forbidden"})
            return
        ct = self.headers.get("Content-Type", "")
        if "application/json" not in ct:
            self._send(415, {"error": "Content-Type must be application/json"})
            return
        cl_raw = self.headers.get("Content-Length")
        if cl_raw is None:
            self._send(411, {"error": "Content-Length required"})
            return
        try:
            length = int(cl_raw)
        except ValueError:
            self._send(400, {"error": "Invalid Content-Length"})
            return
        if length < 0:
            self._send(400, {"error": "Invalid Content-Length"})
            return
        if length > 2048:
            self._send(413, {"error": "Request body too large"})
            return
        try:
            raw_body = self.rfile.read(min(length, 2048)) if length else b"{}"
            body = json.loads(raw_body)
        except Exception:
            self._send(400, {"error": "Invalid JSON"})
            return
        if not isinstance(body, dict):
            self._send(400, {"error": "Body must be a JSON object"})
            return
        pval = body.get("phone") or body.get("p")
        if not isinstance(pval, str):
            self._send(400, {"error": "Missing phone"})
            return
        raw = pval.strip()
        if not raw or len(raw) > 20:
            self._send(400, {"error": "Invalid phone number"})
            return
        result = analyze_phone(raw)
        self._send(200, result)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def _send(self, code, data):
        body = json.dumps(data).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self._cors()
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _cors(self):
        origin = self.headers.get("Origin", "")
        allowed = os.environ.get("ALLOWED_ORIGIN", "https://agamotto-osint.vercel.app")
        if origin == allowed:
            self.send_header("Access-Control-Allow-Origin", allowed)
            self.send_header("Vary", "Origin")
        self.send_header("Access-Control-Allow-Methods", "POST, OPTIONS")

    def log_message(self, fmt, *args):
        pass
