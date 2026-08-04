+++
id = "tattoo-ai-os.identity-resolution"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Identity resolution

The evidence-backed process of determining whether records from one or more
systems refer to the same real person, organization, project, appointment, or
other domain entity.

## Exclusions

- Matching solely because names look similar.
- Silently merging two records.
- Treating a model probability as confirmed identity.
- Assuming one email address always represents one person.
- Destructive deduplication without retained evidence.

## Implications

- Results are confirmed, provisional, unresolved, conflicted, or rejected.
- Consequential actions may require confirmed identity.
- Provisional associations remain reversible.
- Conflicting evidence blocks actions requiring certainty.
- Source identities and history survive merges.
