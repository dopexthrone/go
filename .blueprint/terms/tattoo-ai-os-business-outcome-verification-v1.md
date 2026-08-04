+++
id = "tattoo-ai-os.business-outcome-verification"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Business outcome verification

The evidence-backed determination of whether the intended observable business
change occurred after an action or workflow completed, using criteria, evidence
sources, and measurement rules defined before execution.

## Exclusions

- Successful API response.
- Passing software tests.
- An action being executed.
- Human approval.
- A model claiming the outcome probably occurred.
- A metric without a declared baseline or expected change.

## Implications

- Technical and business success are separate.
- Criteria are defined before consequential execution.
- Inconclusive evidence is not success.
- Adverse effects remain visible after technical success.
- Verified outcomes inform future decisions.
