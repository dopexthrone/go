# Verified bounded execution and repair design

```text
ActionPacket + ExecutionRecord
  → independent validation
  → accepted | classified failed execution
  → dependency-bounded repair objective
```

An execution is accepted only through the existing all-passing validator gate.
A failed record must retain a failure class and failed validation before the
engine may compile a repair. The repair copies only the packet requirements,
affected architecture, permitted paths, commands, and reversibility; it cannot
broaden scope or create an execution authorization.
