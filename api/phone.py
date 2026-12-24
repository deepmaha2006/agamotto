from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse
import json, os, re

try:
    import phonenumbers
    from phonenumbers import NumberParseException, PhoneNumberType, geocoder, carrier
    HAS_PN = True
except ImportError:
    HAS_PN = False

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

    carrier_name = None
    try:
        cn = carrier.name_for_number(pn, "en")
        if cn and cn.lower() not in ("", "unknown"):
            carrier_name = cn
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

    # Optional Twilio Lookup v2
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
                        carrier_name = lti["carrier_name"]
                    twilio_info = {"mobile_country_code": lti.get("mobile_country_code"),
                                   "mobile_network_code": lti.get("mobile_network_code")}
        except Exception:
            pass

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
        "twilio": twilio_info,
    }


class handler(BaseHTTPRequestHandler):
    def do_GET(self):
        parsed = urlparse(self.path)
        params = parse_qs(parsed.query)
        raw = (params.get("p") or params.get("phone") or [""])[0].strip()
        if not raw:
            self._send(400, {"error": "Missing phone parameter ?p="})
            return
        result = analyze_phone(raw)
        self._send(200, result)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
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
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, OPTIONS")

    def log_message(self, fmt, *args):
        pass
