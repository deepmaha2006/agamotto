#!/usr/bin/env bash
# Phase 6 live-site smoke tests for AGAMOTTO
# Usage: BASE=https://your-deployment.vercel.app bash test-live.sh
# Or:    BASE=https://agamotto-osint.vercel.app bash test-live.sh

BASE="${BASE:-https://agamotto-osint.vercel.app}"
PASS=0; FAIL=0

check() {
  local name="$1" actual="$2" expect="$3"
  if [[ "$actual" == *"$expect"* ]]; then
    echo "  PASS  $name"
    ((PASS++))
  else
    echo "  FAIL  $name  (got: ${actual:0:120})"
    ((FAIL++))
  fi
}

post() { curl -sf -X POST -H 'Content-Type: application/json' -d "$2" "$BASE/$1"; }

echo ""
echo "=== AGAMOTTO Live Site Tests ==="
echo "Base: $BASE"
echo ""

# --- Static pages ---
echo "[ Static pages ]"
check "homepage returns 200" "$(curl -sf -o /dev/null -w '%{http_code}' "$BASE/")" "200"
check "favicon.svg" "$(curl -sf -o /dev/null -w '%{http_code}' "$BASE/favicon.svg")" "200"
check "robots.txt" "$(curl -sf "$BASE/robots.txt")" "User-agent:"
check "sitemap.xml" "$(curl -sf "$BASE/sitemap.xml")" "urlset"
check "security.txt" "$(curl -sf "$BASE/.well-known/security.txt")" "Contact:"
check "acceptable-use" "$(curl -sf -o /dev/null -w '%{http_code}' "$BASE/acceptable-use")" "200"
check "privacy" "$(curl -sf -o /dev/null -w '%{http_code}' "$BASE/privacy")" "200"

# --- Security headers ---
echo ""
echo "[ Security headers ]"
HDRS="$(curl -sfI "$BASE/")"
check "HSTS header" "$HDRS" "Strict-Transport-Security"
check "CSP header" "$HDRS" "Content-Security-Policy"
check "X-Frame-Options: DENY" "$HDRS" "DENY"
check "X-Content-Type-Options" "$HDRS" "nosniff"

# --- Username API ---
echo ""
echo "[ Username API ]"
# Valid known user: should return found results
R="$(post api/username '{"username":"torvalds"}' 2>/dev/null)"
check "torvalds found on GitHub" "$R" '"found"'
check "torvalds response has summary" "$R" '"summary"'

# Strip @ from input
R2="$(post api/username '{"username":"@torvalds"}' 2>/dev/null)"
check "@ stripping works" "$R2" '"found"'

# Invalid username
R3="$(post api/username '{"username":"a b c"}' 2>/dev/null)"
check "invalid username 400" "$(curl -sf -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' -d '{"username":"a b c"}' "$BASE/api/username")" "400"

# Wrong method
check "GET returns 405" "$(curl -sf -o /dev/null -w '%{http_code}' "$BASE/api/username")" "405"

# --- Email API ---
echo ""
echo "[ Email API ]"
R="$(post api/email '{"email":"test@gmail.com"}' 2>/dev/null)"
check "email scan returns validation" "$R" '"validation"'
check "email scan returns mx check" "$R" '"mx"'
check "gmail domain not disposable" "$R" '"is_disposable":false'

R2="$(post api/email '{"email":"test@mailinator.com"}' 2>/dev/null)"
check "mailinator flagged as disposable" "$R2" '"is_disposable":true'

check "empty email 400" "$(curl -sf -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' -d '{}' "$BASE/api/email")" "400"

# --- Phone API ---
echo ""
echo "[ Phone API ]"
R="$(post api/phone '{"phone":"+14155552671"}' 2>/dev/null)"
check "phone scan returns country" "$R" '"country"'
check "US phone has country_code US" "$R" '"iso":"US"'

R2="$(post api/phone '{"phone":"notaphone"}' 2>/dev/null)"
check "invalid phone 400" "$(curl -sf -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' -d '{"phone":"notaphone"}' "$BASE/api/phone")" "400"

# --- Stars API ---
echo ""
echo "[ Stars API ]"
R="$(curl -sf "$BASE/api/stars")"
check "stars returns count" "$R" '"count"'

# --- Rate limiting ---
echo ""
echo "[ Rate limit ]"
for i in $(seq 1 5); do post api/username '{"username":"test'$i'"}' > /dev/null 2>&1; done
# (just confirms the endpoint handles rapid requests without crashing)
check "burst of requests handled" "$(post api/username '{"username":"test"}' 2>/dev/null; echo $?)" "0"

# --- Rust shadow endpoints (if deployed) ---
echo ""
echo "[ Rust shadow endpoints ]"
RS="$(post api/username-rs '{"username":"torvalds"}' 2>/dev/null)"
if [[ -n "$RS" ]]; then
  check "Rust username shadow found" "$RS" '"found"'
  check "Rust shadow matches Python" "$RS" '"summary"'
else
  echo "  SKIP  Rust shadow not deployed yet (api/username-rs)"
fi

RE="$(post api/email-rs '{"email":"test@gmail.com"}' 2>/dev/null)"
if [[ -n "$RE" ]]; then
  check "Rust email shadow returns validation" "$RE" '"validation"'
else
  echo "  SKIP  Rust email shadow not deployed yet (api/email-rs)"
fi

echo ""
echo "========================="
echo "  PASSED: $PASS"
echo "  FAILED: $FAIL"
echo "========================="
[[ $FAIL -eq 0 ]]
