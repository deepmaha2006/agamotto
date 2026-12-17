from __future__ import annotations

import asyncio
import hashlib
import re
from typing import Optional

import aiohttp

from core.models import EmailResult, EmailBreachEntry, SiteResult, Status
from core.scanner import AsyncScanner, get_user_agent

FREE_PROVIDERS = {
    "gmail.com", "yahoo.com", "hotmail.com", "outlook.com", "live.com",
    "icloud.com", "me.com", "mac.com", "protonmail.com", "proton.me",
    "tutanota.com", "zoho.com", "aol.com", "yandex.com", "yandex.ru",
    "mail.ru", "gmx.com", "gmx.net", "web.de", "inbox.com", "rediffmail.com",
    "fastmail.com", "hushmail.com", "mailfence.com", "guerrillamail.com",
    "sharklasers.com", "guerrillamailblock.com", "grr.la", "guerrillamail.info",
    "dispostable.com", "yopmail.com", "emailondeck.com", "mailinator.com",
    "trashmail.com", "getairmail.com", "mailnull.com", "spamgourmet.com",
}

DISPOSABLE_PROVIDERS = {
    "mailinator.com", "guerrillamail.com", "tempmail.com", "10minutemail.com",
    "throwam.com", "yopmail.com", "dispostable.com", "trashmail.com",
    "sharklasers.com", "guerrillamailblock.com", "grr.la", "guerrillamail.info",
    "emailondeck.com", "mailnull.com", "spamgourmet.com", "fakeinbox.com",
    "maildrop.cc", "nada.email", "discard.email", "tempinbox.com",
    "mailnesia.com", "throwaway.email", "tempail.com",
}

EMAIL_REGEX = re.compile(
    r"^[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}$"
)


def validate_email_format(email: str) -> bool:
    return bool(EMAIL_REGEX.match(email))


def get_email_domain(email: str) -> str:
    return email.split("@")[-1].lower() if "@" in email else ""


def is_disposable(domain: str) -> bool:
    return domain.lower() in DISPOSABLE_PROVIDERS


def is_free_provider(domain: str) -> bool:
    return domain.lower() in FREE_PROVIDERS


def get_gravatar_url(email: str) -> str:
    email_hash = hashlib.md5(email.strip().lower().encode()).hexdigest()
    return f"https://www.gravatar.com/avatar/{email_hash}?d=404&s=200"


async def check_gravatar(email: str, scanner: AsyncScanner) -> Optional[str]:
    url = get_gravatar_url(email)
    code, _, _ = await scanner.get(url)
    if code == 200:
        return url.replace("?d=404&s=200", "?s=200")
    return None


async def check_breaches_free(email: str, scanner: AsyncScanner) -> list[EmailBreachEntry]:
    """Check data breaches via XposedOrNot — 100% free, no API key required.
    Returns breach names the email was exposed in."""
    breaches: list[EmailBreachEntry] = []
    url = f"https://api.xposedornot.com/v1/check-email/{email}"
    try:
        import json as _json
        code, _, body = await scanner.get(url, extra_headers={"Accept": "application/json"})
        if code != 200:
            return breaches
        data = _json.loads(body)
        if data.get("status") != "success":
            return breaches
        # Response: {"breaches": [["BreachName1", "BreachName2"]], ...}
        for group in data.get("breaches", []):
            for name in (group if isinstance(group, list) else [group]):
                if name:
                    breaches.append(EmailBreachEntry(
                        name=name,
                        domain="",
                        breach_date="",
                        description="",
                        data_classes=[],
                    ))
    except Exception:
        pass
    return breaches


async def check_email_on_platforms(
    email: str,
    scanner: AsyncScanner,
) -> list[SiteResult]:
    """Find social profiles by scanning derived usernames across top platforms."""
    import re as _re
    from modules.username import load_sites, filter_sites, build_scan_tasks
    from core.scanner import AsyncScanner as _Scanner

    local = email.split("@")[0]
    username = _re.sub(r"[^a-zA-Z0-9._\-]", "", local)
    if not username or len(username) < 2:
        return []

    all_sites = load_sites()
    sites = filter_sites(
        all_sites,
        categories=["social", "tech", "gaming", "music", "video", "professional"],
        nsfw=False,
    )
    sites_limited = dict(list(sites.items())[:80])
    tasks = build_scan_tasks(username, sites_limited)

    platform_scanner = _Scanner(max_concurrent=50, timeout=6)
    async with platform_scanner:
        results = await platform_scanner.scan_sites(tasks, show_progress=False)

    return [r for r in results if r.status == Status.FOUND]


async def hunt_email_username(email: str) -> list[str]:
    """Extract possible usernames from email address."""
    local = email.split("@")[0]
    candidates: list[str] = [local]

    local_clean = re.sub(r"[^a-zA-Z0-9]", "", local)
    if local_clean and local_clean != local:
        candidates.append(local_clean)

    parts = re.split(r"[._\-]", local)
    if len(parts) >= 2:
        candidates.append("".join(parts))
        candidates.append(parts[0])
        if len(parts) > 1:
            candidates.append(f"{parts[0]}{parts[-1]}")

    return list(dict.fromkeys(candidates))


async def scan_email(
    email: str,
    scanner: AsyncScanner,
    also_username: bool = True,
) -> EmailResult:
    if not validate_email_format(email):
        return EmailResult(email=email, valid=False)

    domain = get_email_domain(email)
    result = EmailResult(
        email=email,
        valid=True,
        domain=domain,
        disposable=is_disposable(domain),
        free_provider=is_free_provider(domain),
        associated_usernames=await hunt_email_username(email),
    )

    if also_username:
        gravatar, breaches, social = await asyncio.gather(
            check_gravatar(email, scanner),
            check_breaches_free(email, scanner),
            check_email_on_platforms(email, scanner),
        )
    else:
        gravatar, breaches = await asyncio.gather(
            check_gravatar(email, scanner),
            check_breaches_free(email, scanner),
        )
        social = []

    result.gravatar_url = gravatar
    result.breaches = breaches
    result.social_profiles = social

    common_providers = {
        "gmail.com": "Google",
        "yahoo.com": "Yahoo",
        "hotmail.com": "Microsoft",
        "outlook.com": "Microsoft",
        "icloud.com": "Apple",
        "protonmail.com": "ProtonMail",
        "proton.me": "ProtonMail",
    }
    result.provider = common_providers.get(domain, domain.split(".")[0].capitalize())

    return result
