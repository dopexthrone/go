# ADR-0001: Build for Codex specifically

## Status

Accepted.

## Decision

Blueprint Compiler will first run as a Codex-specific extension using Codex-native repository instructions, skills, MCP, hooks, and later App Server.

## Rationale

- removes generic harness abstraction;
- uses the user’s Codex subscription and local execution environment;
- avoids building another agent loop;
- permits direct use of Codex tools, approvals, and sandbox;
- keeps model access outside the compiler;
- gives a clear path to an HTML workbench through App Server.

## Consequences

- initial UX and packaging are Codex-specific;
- compiler domain logic must still remain independent of Codex;
- other harness adapters are explicitly out of scope until Codex validation succeeds.
