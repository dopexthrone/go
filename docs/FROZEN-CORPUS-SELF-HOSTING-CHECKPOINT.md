# Frozen-corpus self-hosting checkpoint

```text
trusted frozen corpus
  → candidate artifact bytes
  → canonical differential report
  → trusted-validator bridge
  → human-gated promotion with rollback
```

The trusted manifest is immutable input. A byte-identical candidate is eligible
for review only after a persisted differential and validator bridge bind it to
the trusted compiler and manifest hash. Each frozen-category mutation produces
a report difference and blocks review. Promotion remains a pure lifecycle
transition requiring explicit human approval; rollback is retained with the
promotion record.

The checkpoint introduces no automatic promotion, remote execution, provider
catalogue, database, or external policy decision.
