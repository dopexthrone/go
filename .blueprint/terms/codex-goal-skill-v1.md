+++
id = "blueprint.codex-goal-skill"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "codex-integration"]
+++

# Codex goal skill

A repository-local Codex instruction surface that translates `/goal` conversation into typed MCP lifecycle calls and stops before implementation while blocking meaning remains unresolved.

## Exclusions

- Direct authoritative-file edits by Codex.
- Code generation.
- Silent acceptance of model-proposed meanings.

## Implications

- The skill asks only compiler-returned blocking questions.
- Answers are submitted as exact typed term references.
- The final response reports the versioned compilation artifact.
