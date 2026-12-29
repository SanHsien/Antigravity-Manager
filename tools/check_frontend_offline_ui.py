"""Offline production-bundle smoke test for the Windows web frontend.

The test never starts a server.  Playwright intercepts every request, serves the
already-built dist files from TEMP, and supplies only synthetic API responses.
"""

from __future__ import annotations

import argparse
import json
import mimetypes
import os
import sys
from pathlib import Path
from urllib.parse import unquote, urlparse

from playwright.sync_api import Page, Route, sync_playwright


BASE_URL = "http://127.0.0.1:19876"
TARGET_VERSION = "4.8.1"


def fixture_config() -> dict:
    return {
        "language": "zh-TW",
        "theme": "light",
        "auto_refresh": False,
        "refresh_interval": 15,
        "auto_sync": False,
        "sync_interval": 5,
        "default_export_path": None,
        "antigravity_executable": None,
        "antigravity_ide_executable": None,
        "antigravity_cli_executable": None,
        "antigravity_args": [],
        "auto_launch": False,
        "auto_check_update": False,
        "update_check_interval": 24,
        "accounts_page_size": 0,
        "scheduled_warmup": {
            "enabled": False,
            "monitored_models": ["gemini-3-flash", "claude"],
        },
        "quota_protection": {
            "enabled": False,
            "threshold_percentage": 10,
            "monitored_models": ["claude", "gemini-3-flash"],
        },
        "pinned_quota_models": {
            "models": [
                "gemini-3-pro-high",
                "gemini-3-flash",
                "gemini-3.1-flash-image",
                "claude-sonnet-4-6-thinking",
            ]
        },
        "circuit_breaker": {
            "enabled": True,
            "backoff_steps": [60, 300, 1800, 7200],
            "lock_on_zero_quota": False,
        },
        "hidden_menu_items": [],
        "cloudflared": {
            "enabled": False,
            "mode": "quick",
            "port": 7860,
            "token": None,
            "use_http2": True,
        },
        "lightweight_mode": False,
        "suggestion_delete_thinking_store": True,
        "thinking_cleanup_dismissed": True,
        "dismissed_thinking_cleanup_version": TARGET_VERSION,
        "proxy": {
            "enabled": False,
            "allow_lan_access": False,
            "auth_mode": "off",
            "port": 8045,
            "api_key": "fixture-proxy-key",
            "admin_password": None,
            "auto_start": False,
            "custom_mapping": {},
            "request_timeout": 120,
            "enable_logging": False,
            "capture_health_logs": False,
            "log_retention": {
                "max_body_age_hours": 24,
                "max_age_days": 30,
                "max_rows": 100000,
                "max_disk_mb": 1024,
                "max_storage_gb": 1.0,
            },
            "debug_logging": {"enabled": False, "output_dir": None},
            "upstream_proxy": {"enabled": False, "url": ""},
            "only_raw_quota_models": False,
            "user_agent_override": None,
            "saved_user_agent": None,
            "scheduling": {"mode": "CacheFirst", "max_wait_seconds": 45},
            "experimental": {
                "enable_usage_scaling": False,
                "compression_level": "balanced",
                "context_compression_threshold_l1": 0,
                "context_compression_threshold_l2": 0,
                "context_compression_threshold_l3": 0,
                "payload_storage_mode": "simple",
                "log_retention_days": 30,
                "thinking_store_enabled": True,
                "thinking_retention_days": 30,
                "thinking_max_memory_turns": 20,
            },
            "preferred_account_id": None,
            "thinking_budget": {
                "control_source": "gateway",
                "flash_mode": "default",
                "pro_mode": "default",
                "claude_mode": "default",
            },
            "global_system_prompt": {"enabled": False, "content": ""},
            "image_thinking_mode": "enabled",
            "image_scheduler": {"max_concurrency": 1},
            "proxy_pool": {
                "enabled": False,
                "proxies": [],
                "health_check_interval": 300,
                "auto_failover": True,
                "strategy": "priority",
                "account_bindings": {},
            },
        },
    }


def json_response(route: Route, value: object) -> None:
    route.fulfill(
        status=200,
        content_type="application/json",
        body=json.dumps(value, ensure_ascii=False),
    )


def run(dist_root: Path, evidence_path: Path) -> int:
    dist_root = dist_root.resolve()
    if not (dist_root / "index.html").is_file():
        raise FileNotFoundError(f"production bundle is missing: {dist_root / 'index.html'}")

    api_paths: list[str] = []
    blocked_api_paths: list[str] = []
    blocked_other_paths: list[str] = []
    saved_configs: list[dict[str, object]] = []
    console_errors: list[str] = []
    page_errors: list[str] = []
    assertions: list[str] = []
    config = fixture_config()

    def api_fixture(route: Route, path: str) -> bool:
        request = route.request
        method = request.method
        api_paths.append(f"{method} {path}")

        if path == "/api/accounts":
            json_response(route, [])
        elif path == "/api/accounts/active-clients":
            json_response(
                route,
                {
                    "classic_account_id": None,
                    "classic_email": None,
                    "ide_account_id": None,
                    "ide_email": None,
                    "agy_account_id": None,
                    "agy_email": None,
                },
            )
        elif path == "/api/accounts/current":
            json_response(route, None)
        elif path == "/api/config" and method == "GET":
            json_response(route, config)
        elif path == "/api/config" and method == "POST":
            body = json.loads(request.post_data or "{}")
            saved = body.get("config", body)
            if isinstance(saved, dict):
                saved_configs.append(
                    {"language": saved.get("language"), "theme": saved.get("theme")}
                )
            json_response(route, {})
        elif path == "/api/system/updates/check-status":
            json_response(route, False)
        elif path == "/api/system/updates/touch":
            json_response(route, {})
        elif path == "/api/system/data-dir":
            json_response(route, "C:\\synthetic\\antigravity")
        elif path == "/api/system/updates/settings":
            json_response(
                route,
                {"auto_check": False, "last_check_time": 0, "check_interval_hours": 24},
            )
        elif path == "/api/system/autostart/status":
            json_response(route, False)
        elif path == "/api/system/http-api/settings":
            json_response(route, {"enabled": False, "port": 19527})
        elif path == "/api/debug/enabled":
            json_response(route, False)
        elif path == "/api/debug/logs":
            json_response(route, [])
        elif path == "/api/proxy/thinking-store/count":
            json_response(route, 0)
        elif path == "/api/proxy/pool/config":
            json_response(route, config["proxy"]["proxy_pool"])
        else:
            blocked_api_paths.append(f"{method} {path}")
            route.abort()
        return True

    def handle_route(route: Route) -> None:
        parsed = urlparse(route.request.url)
        path = unquote(parsed.path)
        if path.startswith("/api/"):
            api_fixture(route, path)
            return

        if parsed.netloc != urlparse(BASE_URL).netloc:
            blocked_other_paths.append(f"{route.request.method} {path}")
            route.abort()
            return

        if route.request.method != "GET":
            blocked_other_paths.append(f"{route.request.method} {path}")
            route.abort()
            return

        relative = "index.html" if path in ("", "/") else path.lstrip("/")
        candidate = (dist_root / relative).resolve()
        try:
            candidate.relative_to(dist_root)
        except ValueError:
            blocked_other_paths.append(f"GET {path}")
            route.abort()
            return
        if not candidate.is_file():
            blocked_other_paths.append(f"GET {path}")
            route.abort()
            return
        route.fulfill(path=str(candidate))

    def assert_visible(page: Page, selector: str, label: str) -> None:
        page.locator(selector).first.wait_for(state="visible")
        assertions.append(label)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chrome", headless=True)
        context = browser.new_context(
            service_workers="block", viewport={"width": 1440, "height": 960}
        )
        page = context.new_page()
        page.route("**/*", handle_route)
        page.on("console", lambda message: console_errors.append(message.text) if message.type == "error" else None)
        page.on("pageerror", lambda error: page_errors.append(str(error)))

        try:
            page.goto(f"{BASE_URL}/", wait_until="domcontentloaded")
            page.locator('input[type="password"]').fill("fixture-admin-key")
            page.locator('button[type="submit"]').click()
            page.get_by_role("link", name="帳號管理", exact=True).wait_for(state="visible")
            assert_visible(page, 'text="總帳號數"', "login and dashboard render")

            page.get_by_role("link", name="帳號管理", exact=True).click()
            page.wait_for_url("**/accounts")
            assert_visible(page, 'text="帳號管理"', "route change to accounts")

            page.get_by_role("link", name="設定", exact=True).click()
            page.wait_for_url("**/settings")
            assert_visible(page, 'text="通用設定"', "route change to settings")

            page.locator('button[title="語言"]').click()
            page.get_by_role("button", name="EN English", exact=True).click()
            page.get_by_role("link", name="Settings", exact=True).wait_for(state="visible")
            assertions.append("language switch to English")

            page.locator('button[title="Language"]').wait_for(state="visible")
            page.locator('button[title="Switch to Dark Mode"]').click()
            page.wait_for_function(
                "document.documentElement.classList.contains('dark') && "
                "document.documentElement.getAttribute('data-theme') === 'dark'"
            )
            assertions.append("theme switch to dark")
        finally:
            context.close()
            browser.close()

    evidence = {
        "status": "passed" if not (blocked_api_paths or page_errors or console_errors) else "failed",
        "bundle": str(dist_root),
        "api_paths": sorted(set(api_paths)),
        "saved_config_updates": saved_configs,
        "assertions": assertions,
        "blocked_api_paths": blocked_api_paths,
        "blocked_other_paths": blocked_other_paths,
        "console_errors": console_errors,
        "page_errors": page_errors,
    }
    evidence_path.parent.mkdir(parents=True, exist_ok=True)
    evidence_path.write_text(json.dumps(evidence, ensure_ascii=False, indent=2), encoding="utf-8")

    if blocked_api_paths:
        raise AssertionError(f"unhandled API fixture paths: {blocked_api_paths}")
    if page_errors:
        raise AssertionError(f"page errors: {page_errors}")
    if console_errors:
        raise AssertionError(f"console errors: {console_errors}")
    print(json.dumps({"status": evidence["status"], "assertions": assertions}, ensure_ascii=False))
    print(f"evidence: {evidence_path}")
    return 0


def main() -> int:
    temp_root = Path(os.environ.get("TEMP") or os.environ.get("TMP") or ".")
    default_bundle = temp_root / "fleet48-agm-ui-6-1229" / "dist"
    default_evidence = temp_root / "fleet48-agm-ui-6-1229" / "offline-ui-evidence.json"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dist", type=Path, default=default_bundle)
    parser.add_argument("--evidence", type=Path, default=default_evidence)
    args = parser.parse_args()
    return run(args.dist, args.evidence)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"offline frontend UI check failed: {error}", file=sys.stderr)
        raise
