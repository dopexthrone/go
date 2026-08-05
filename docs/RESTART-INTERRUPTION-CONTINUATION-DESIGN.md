# Restart and interruption continuation design

```text
authoritative BuildLoopState
  → pre-state hash + selected LoopDecision
  → pending ContinuationRecord
  → Git-backed interruption record
  → reload + hash and decision revalidation
  → consumed ContinuationRecord | deterministic rejection
```

The continuation record is not an execution authorization. It names the exact
pre-state and selected decision before interruption. Resume computes the current
state hash and selection again; any mismatch rejects the continuation without
changing authoritative loop state. A successful resume consumes the record, so
the same cycle cannot be resumed again. The proof exercises two independent
cycles, repeat consumption rejection, and a stale-state rejection.

The source layer persists records under `.blueprint/continuations/`. It does
not reconstruct state from transcript context, execute an objective, or grant
authority for a consequential action.
