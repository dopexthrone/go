# Blueprint Compiler M10 v1.1.3

This release adds a read-only authoritative loop-selection operation.

## Proven

- `blueprint workbench select` reads only `.blueprint/loop/state-v1.json`;
- selection honors a persisted stop reason;
- only `Ready` objectives are eligible;
- priority ordering is deterministic and stable;
- no authoritative bytes are written by selection;
- the M10 loop-selection goal compiles with zero detected holes and
  provisional closure;
- M0–M9 historical behavior remains covered by the full workspace suite.

## Explicitly inactive

UI, App Server, SQLite, networking, autonomous continuation, and arbitrary
repository mutation remain outside M10 scope.

## Evidence

- loop-selection compilation SHA-256: `53130871e6a5ae33adacb6b7a863656922ad242fab00507468da53b79f50bc75`
- authoritative workbench projection SHA-256: `39a7acf511400e485d1a38c2d9642fcc69f3bcb04d061bda60c6be474ce20fa7`
- Cargo.lock SHA-256: `31c20e522fc04502d0566fae22c016179c3b1dada17420ec183e0b47322bdfdc`
- Rust toolchain: `rustc 1.91.1`, `cargo 1.91.1`
- validation: full workspace tests, Clippy with `-D warnings`, formatting, and
  `git diff --check`
