# UserPromptSubmit ingestion contract

The configured hook is `/Users/motherlabs/.codex/compiler/bin/route.sh`,
invoked by `~/.codex/hooks.json`. Its stdout is a Codex hook protocol stream,
not a general log stream.

## Required behavior

For valid input, stdout must contain one JSON object with:

```json
{
  "hookSpecificOutput": {
    "hookEventName": "UserPromptSubmit",
    "additionalContext": "..."
  }
}
```

Diagnostics belong on stderr. A slash command passes through without claiming
compiler ingestion. Malformed input produces a visible degraded-mode JSON
response, performs no authoritative mutation, and does not claim ingestion.

The hook is advisory context injection. It does not make a prompt authoritative;
USC contracts and deterministic validation remain the authority boundary.

## Current evidence

The previous route implementation emitted plain text through heredocs and
returned no protocol object for covered or slash-command paths. The active Codex
client reported `UserPromptSubmit hook (failed): hook returned invalid user
prompt submit JSON output`. The route emitter returns the documented JSON shape
for repeated synthetic invocations. Direct shell verification passes repeated
prompts; live Codex-window behavior remains an open integration claim until
repeated prompts are observed without client errors.

## Safety rule

```text
hook failure
→ no authoritative mutation
→ visible degraded-mode state
→ conversation may continue
→ compiler cannot claim prompt ingestion
```

The home enforcement layer was edited only under the bounded
`ct-20260804-user-prompt-hook-repair` contract. That contract was retired by
rebinding the standing operator contract, which again has `self_mod: false`.
