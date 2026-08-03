# Decision quality

“Best” is not universal. Every decision must define:

- hard constraints that eliminate invalid options;
- soft criteria that rank valid options;
- evidence supporting each claim;
- material alternatives;
- downstream consequences;
- reversibility;
- validation obligations;
- confidence dimensions.

Do not reduce non-negotiable invariants to weighted scores.

Default project optimization direction:

```text
maximize:
    trusted business outcome
    correctness
    semantic closure
    dependency closure
    reuse
    reversibility
    observability
    future options preserved
    value per unit of complexity

minimize:
    unsupported assumptions
    custom code
    moving parts
    vendor lock-in
    operational burden
    hidden coupling
    irreversible architecture
```

The default is only a starting decision kernel. Specific decisions must refine it.
