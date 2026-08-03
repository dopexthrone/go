+++
id = "language.semantic-term"
version = 1
status = "locked"
scope = ["blueprint-compiler", "codex-execution"]
+++

# Semantic term

A word or phrase whose meaning has been sufficiently resolved within a context that it can be reused without reopening its interpretation.

## Exclusions

- A tokenizer token.
- An ordinary phrase whose meaning remains open.
- A phrase interpreted independently on every model run.
- A phrase whose scope is unspecified when scope changes its meaning.
- A phrase silently broadened or narrowed for convenience.

## Implications

- Decision-bearing phrases must resolve before controlling execution.
- A registered version is immutable.
- A change in meaning creates a new version.
- Uses that exceed the term’s scope require a different term or version.
- Conformance can be tested through examples, counterexamples, exclusions, and implications.

## Examples

- `semantic term`, under this definition and scope.
- `context saturation`, after its stopping condition and decision scope are registered.

## Counterexamples

- `better architecture`, without a registered quality function.
- `simple onboarding`, without observable thresholds.
