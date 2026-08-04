# M9 trusted-validator architecture decision

Status: blocked pending explicit architecture authorization.

## Decision question

How can sealed compiler M8 validate a newly introduced M9 compiler pass while
remaining the validation authority?

## Facts

- M8 can validate its existing semantic and graph outputs through the signed
  CLI and frozen M0/M1 hashes.
- M8 has no `FrozenCorpusManifest`, differential-report, or promotion-lifecycle
  interface.
- M9 adds those contracts in the candidate compiler.
- Therefore M8 cannot invoke or interpret the new M9 pass without either a
  compatibility adapter or a separately authorized validator boundary.

## Alternatives

| Alternative | Consequence | Decision state |
|---|---|---|
| Modify sealed M8 | Rewrites historical authority and invalidates the baseline | rejected |
| Treat candidate M9 as its own validator | Candidate validates itself; trusted-old authority is bypassed | rejected |
| Use an unversioned external script as authority | Validation semantics leave the compiler and are not self-hosted | rejected |
| Stage a version-independent validator artifact before M9 promotion | M8 validates a stable artifact contract; M9 emits it; human approves the first bridge | candidate, requires authorization |

## Required next decision

Authorize the staged bridge: define a version-independent canonical validator
artifact and have the trusted M8 release validate only that artifact contract.
The candidate M9 pass must emit the artifact, and its hash, schema, and
classification must be included in signed promotion evidence. No M9 pass
promotion is valid until the bridge is accepted.

Until this decision is authorized and implemented, M9 must stop before claiming
safe self-hosting. M10 remains inactive.
