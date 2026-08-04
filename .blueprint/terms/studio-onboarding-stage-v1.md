+++
id = "blueprint.studio-onboarding-stage"
version = 1
status = "locked"
scope = ["blueprint-compiler-m11", "blueprint-compiler-m12"]
+++

# Studio onboarding stage

A bounded pre-implementation stage in which one studio supplies or confirms
its connector choices, authority, identity rules, workflow policy, permissions,
approval requirements, and validation evidence before those choices govern
implementation.

## Exclusions

- Treating another studio's policy as this studio's default.
- Hardwiring unresolved policy into shared product behavior.
- Treating onboarding completion as proof that the business outcome occurred.

## Implications

- Missing onboarding inputs remain explicit semantic holes or configuration gaps.
- The compiler may ask, compare, and preserve alternatives during onboarding.
- Accepted onboarding state is versioned and traceable to the studio.
