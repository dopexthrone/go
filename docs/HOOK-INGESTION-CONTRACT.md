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
prompt submit JSON output`. The documented JSON shape above is therefore the
compatibility target for the local hook.

## Safety rule

```text
hook failure
→ no authoritative mutation
→ visible degraded-mode state
→ conversation may continue
→ compiler cannot claim prompt ingestion
```

The home enforcement layer must be edited only under an explicit `self_mod`
contract. The standing operator contract intentionally withholds that permit;
the repair remains blocked until that authority is deliberately granted.
