# M9 trusted-validator architecture decision

Status: authorized and implemented as the M9 staged bridge.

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
| Stage a version-independent validator artifact before M9 promotion | M8-compatible tooling validates a stable artifact contract; M9 emits it; human approves the first bridge | selected and implemented |

## Implemented bridge

`TrustedValidatorArtifact` is a version-independent canonical JSON contract. It
binds the trusted compiler, candidate compiler, frozen manifest hash, sorted
differential classifications, eligibility, and its own artifact hash. The CLI
can emit and persist it with `self-host verify --bridge`; promotion evidence
must now include its hash. M9 remains subject to the old-compiler release
boundary proof, but the architecture decision itself is resolved.
