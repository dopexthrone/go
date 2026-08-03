# Outcome back-engineering

Every planning cycle begins from an observable outcome that must be trusted.

```text
outcome
→ evidence required to trust it
→ proof obligations
→ invariants
→ invalid and failure states
→ required behaviour
→ required state model
→ interfaces and data sources
→ architecture decisions
→ bounded build objectives
→ code
→ runtime validation
```

Example:

```text
Outcome:
A remote studio owner can trust daily chair occupancy.

Proof obligations:
- each occupied chair maps to a renter;
- the date and chair are identified;
- payment state is known;
- attendance is confirmed;
- cancelled rentals are excluded;
- disputed evidence remains visible.
```

The code is compiled from proof obligations rather than feature ideas.
