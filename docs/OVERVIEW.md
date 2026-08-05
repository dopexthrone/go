# Go overview

Go is a delivery compiler. It receives a desired result and compiles the
smallest verifiable path to it.

The primary unit of work is not a feature. It is an outcome with boundaries:
what must be true, what evidence is required, what remains unresolved, and how
the result will be checked. Implementation paths can change without changing
the intended outcome or its rails.

## Operating model

```text
outcome
→ terms and unknowns
→ evidence and decisions
→ dependency-aware objective
→ bounded action
→ deterministic validation
→ signed release record
```

The repository is the source of record. Records are canonical, versioned, and
reviewable. A term is locked before it controls an implementation decision;
unknowns block consequential work; evidence is qualified before it admits a
claim.

## Safety boundaries

Go does not treat plausible language as proof. It does not silently replace
unknown meaning, use a second database as authority, or allow a failed check to
become an accepted release. Human approval remains required for policy,
authorization, protected systems, and irreversible decisions.

## Current checkpoint

The signed architecture checkpoint records the compiler gates already proven
and the boundaries of those proofs. See
[Architecture checkpoint](ARCHITECTURE-CHECKPOINT.md).
