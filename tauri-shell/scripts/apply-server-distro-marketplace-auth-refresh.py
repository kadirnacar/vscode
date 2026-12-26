#!/usr/bin/env python3
"""Refresh Agent Host marketplace inventories after server-distro authentication."""
from __future__ import annotations
import sys
from pathlib import Path

MARKER = "TAURI_SERVER_DISTRO_MARKETPLACE_AUTH_REFRESH_V0_0_58"
CHAT_PATH = Path("src/vs/workbench/contrib/chat/browser/agentSessions/agentHost/agentHostChatContribution.ts")
PROVIDER_PATH = Path("src/vs/workbench/contrib/chat/browser/agentSessions/agentHost/agentHostCustomizationMarketplaceInstallProvider.ts")

CHAT_REPLACEMENTS = (
    ("import { Event } from '../../../../../../base/common/event.js';\n",
     "import { Emitter, Event } from '../../../../../../base/common/event.js';\n", "Emitter import"),
    ("\tprivate readonly _authTokenCache = new AgentHostAuthTokenCache();\n",
     "\tprivate readonly _authTokenCache = new AgentHostAuthTokenCache();\n"
     "\t/** " + MARKER + ": invalidate installed Skills/MCP inventories after authentication. */\n"
     "\tprivate readonly _onDidChangeMarketplaceAuthentication = this._register(new Emitter<void>());\n",
     "marketplace authentication event"),
    ("\t\tstore.add(this._defaultAccountService.onDidChangeDefaultAccount(() => {\n"
     "\t\t\tthis._authenticateWithServer(this._getRootAgents()).catch(() => { /* best-effort */ });\n"
     "\t\t}));\n",
     "\t\tstore.add(this._defaultAccountService.onDidChangeDefaultAccount(() => {\n"
     "\t\t\tthis._authenticateWithServer(this._getRootAgents(), true).catch(() => { /* best-effort */ });\n"
     "\t\t}));\n", "default-account authentication refresh"),
    ("\t\tstore.add(this._authenticationService.onDidRegisterAuthenticationProvider(() => {\n"
     "\t\t\tthis._authenticateWithServer(this._getRootAgents()).catch(() => { /* best-effort */ });\n"
     "\t\t}));\n",
     "\t\tstore.add(this._authenticationService.onDidRegisterAuthenticationProvider(() => {\n"
     "\t\t\tthis._authenticateWithServer(this._getRootAgents(), true).catch(() => { /* best-effort */ });\n"
     "\t\t}));\n", "authentication-provider refresh"),
    ("\t\tawait this._authenticateWithServer(this._getRootAgents());\n",
     "\t\tawait this._authenticateWithServer(this._getRootAgents(), true);\n", "authentication-session refresh"),
    ("\tprivate async _authenticateWithServer(agents: readonly AgentInfo[]): Promise<void> {\n",
     "\tprivate async _authenticateWithServer(agents: readonly AgentInfo[], refreshMarketplaceInventory = false): Promise<void> {\n",
     "authentication method option"),
    ("\t\t} finally {\n"
     "\t\t\tif (isCurrent()) {\n"
     "\t\t\t\tthis._agentHostService.setAuthenticationPending(false);\n"
     "\t\t\t}\n"
     "\t\t\tif (isInitialAuthentication) {\n"
     "\t\t\t\tmark('code/agentHost/didAuthenticate');\n"
     "\t\t\t}\n"
     "\t\t}\n",
     "\t\t} finally {\n"
     "\t\t\tif (isCurrent()) {\n"
     "\t\t\t\tthis._agentHostService.setAuthenticationPending(false);\n"
     "\t\t\t\tif (isInitialAuthentication || refreshMarketplaceInventory) {\n"
     "\t\t\t\t\tthis._onDidChangeMarketplaceAuthentication.fire();\n"
     "\t\t\t\t}\n"
     "\t\t\t}\n"
     "\t\t\tif (isInitialAuthentication) {\n"
     "\t\t\t\tmark('code/agentHost/didAuthenticate');\n"
     "\t\t\t}\n"
     "\t\t}\n", "post-authentication inventory invalidation"),
    ("\t\t\t\tAgentHostCustomizationMarketplaceInstallProvider,\n"
     "\t\t\t\tagent.provider,\n"
     "\t\t\t\t() => this._resolveMarketplaceAuthenticationInteractively(this._protectedResourcesService.getProtectedResources(agent.provider) ?? []),\n"
     "\t\t\t\tundefined,\n"
     "\t\t\t))\n",
     "\t\t\t\tAgentHostCustomizationMarketplaceInstallProvider,\n"
     "\t\t\t\tagent.provider,\n"
     "\t\t\t\t() => this._resolveMarketplaceAuthenticationInteractively(this._protectedResourcesService.getProtectedResources(agent.provider) ?? []),\n"
     "\t\t\t\tundefined,\n"
     "\t\t\t\tthis._onDidChangeMarketplaceAuthentication.event,\n"
     "\t\t\t))\n", "Marketplace provider authentication event wiring"),
)
PROVIDER_REPLACEMENTS = (
    ("\t\tprivate readonly target: IAgentHostCustomizationMarketplaceTarget | undefined,\n",
     "\t\tprivate readonly target: IAgentHostCustomizationMarketplaceTarget | undefined,\n"
     "\t\t// " + MARKER + ": refresh inventory when server-distro auth reaches Agent Host.\n"
     "\t\tauthenticationChanged: Event<void> | undefined,\n", "authentication-change event parameter"),
    ("\t\tthis.onDidChange = Event.any(\n"
     "\t\t\tthis._onDidChange.event,\n",
     "\t\tthis.onDidChange = Event.any(\n"
     "\t\t\tthis._onDidChange.event,\n"
     "\t\t\t...(authenticationChanged ? [authenticationChanged] : []),\n",
     "Marketplace inventory refresh subscription"),
)

def apply_replacements(source: str, replacements: tuple[tuple[str, str, str], ...], path: Path) -> str:
    updated = source
    for original, replacement, label in replacements:
        count = updated.count(original)
        if count != 1:
            raise ValueError(f"{path}: expected exactly one {label} source anchor; found {count}")
        updated = updated.replace(original, replacement, 1)
    return updated

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-server-distro-marketplace-auth-refresh.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    chat_path, provider_path = root / CHAT_PATH, root / PROVIDER_PATH
    for target in (chat_path, provider_path):
        if not target.is_file():
            print(f"[FAIL] Marketplace auth-refresh source not found: {target}", file=sys.stderr)
            return 1
    chat_source = chat_path.read_text(encoding="utf-8")
    provider_source = provider_path.read_text(encoding="utf-8")
    chat_marked, provider_marked = MARKER in chat_source, MARKER in provider_source
    if chat_marked and provider_marked:
        print(f"[SKIP] {MARKER} is already applied to both Workbench sources.")
        return 0
    if chat_marked or provider_marked:
        print(f"[FAIL] Partial {MARKER} state detected; refusing to modify either source.", file=sys.stderr)
        return 1
    try:
        # Validate all anchors in memory before writing either Workbench source.
        updated_chat = apply_replacements(chat_source, CHAT_REPLACEMENTS, CHAT_PATH)
        updated_provider = apply_replacements(provider_source, PROVIDER_REPLACEMENTS, PROVIDER_PATH)
    except ValueError as error:
        print(f"[FAIL] {error}", file=sys.stderr)
        return 1
    chat_path.write_text(updated_chat, encoding="utf-8")
    provider_path.write_text(updated_provider, encoding="utf-8")
    print(f"[PASS] Applied {MARKER} to Agent Host and Marketplace Workbench sources.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
