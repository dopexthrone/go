+++
id = "blueprint.typed-lifecycle-tool"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "mcp-boundary"]
+++

# Typed lifecycle tool

An MCP operation with a closed input schema that maps to one compiler-owned goal lifecycle transition and cannot address arbitrary files or graph records.

## Exclusions

- A generic JSON patch endpoint.
- A tool that bypasses deterministic validation.
- A model invocation hidden inside compiler code.

## Implications

- Tool names and input schemas are inspectable through `tools/list`.
- Invalid arguments produce typed errors.
- Authoritative writes occur only inside named lifecycle transitions.
