+++
id = "blueprint.mcp-lifecycle-server"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "codex-integration"]
+++

# MCP lifecycle server

A local Rust process exposing only typed Blueprint lifecycle operations over the MCP JSON-RPC stdio boundary.

## Exclusions

- A remote service.
- Arbitrary graph mutation.
- Code generation or model access.

## Implications

- MCP initialization and tool discovery are explicit protocol states.
- Tool failures remain structured and observable.
- Codex integration stays outside compiler domain logic.
