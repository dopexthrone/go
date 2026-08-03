# Decision state

```text
Discovered
→ Framing
→ BlockedByMeaning
→ ExploringAlternatives
→ Evaluating
→ Compiled
→ Implemented
→ Validating
→ Validated
```

Any state may become `Invalidated` or `Superseded`.

A decision reaches `Compiled` only when:

- decision-bearing terms resolve;
- hard constraints are declared;
- at least one valid alternative exists;
- material alternatives were compared;
- dependencies are sufficiently closed;
- consequences are traced;
- deterministic tests exist;
- blocking unknowns are absent.

A compiled decision is an implementable choice under current evidence, not proven reality.
