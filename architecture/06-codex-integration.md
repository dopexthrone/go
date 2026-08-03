# Codex-specific integration

Bootstrap inside the normal Codex CLI.

```text
User
→ Codex skill or command
→ Blueprint MCP tool
→ local Rust compiler
→ structured result
→ Codex reasoning or implementation
→ Blueprint validation hook
→ accepted or rejected state
```

Planned Codex surfaces:

- `AGENTS.md` for repository-wide constraints;
- skills for `/goal`, `/expand`, `/resolve`, `/decide`, `/act`, `/verify`;
- MCP server for deterministic compiler operations;
- hooks for lifecycle enforcement;
- App Server later for the dedicated HTML workbench.

Do not build the App Server client in M0.

The MCP API must expose lifecycle operations, not arbitrary graph mutation.
