+++
id = "blueprint.studio-selected-source-authority"
version = 1
status = "locked"
scope = ["blueprint-compiler-m11"]
+++

# Studio-selected source authority

The authority for a capability is selected by the studio from the services it
has elected to connect and authorize; no provider is globally authoritative by
default.

## Exclusions

- Treating any provider as authoritative without studio authorization.
- Merging conflicting providers without a compiled precedence rule.
- Treating connector availability as proof of business meaning.

## Implications

- Authority is capability- and studio-scoped.
- Provider selection and permission scope are explicit compiler inputs.
- Conflicting or absent sources remain visible as unresolved state.
