# Validation contract

Validation is independent of the model that produced the change.

Validation categories:

## Semantic

- term references exist;
- locked terms are unchanged;
- exclusions are respected;
- required implications remain true;
- blocking semantic holes were not ignored.

## Graph

- dependencies exist;
- stale decisions were not used;
- prohibited cycles are absent;
- implementation traces to a source outcome or defect.

## Repository

- changed paths are allowed;
- forbidden paths are untouched;
- required commands executed;
- action artifact hash matches.

## Code

- formatting;
- type checks;
- lints;
- unit tests;
- integration tests;
- architecture tests.

A model explanation cannot override a deterministic validation failure.
