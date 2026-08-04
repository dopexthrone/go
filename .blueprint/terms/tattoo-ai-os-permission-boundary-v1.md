+++
id = "tattoo-ai-os.permission-boundary"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Permission boundary

A rule defining whether a specific actor or agent may read, propose, approve,
execute, modify, or disclose a particular resource, field, action, or workflow
transition within a defined tenant and operational context.

## Exclusions

- A generic role name without action-specific rules.
- Model judgment about whether access seems reasonable.
- User-interface visibility alone.
- Possession of a tool or credential.
- Permission inherited across studio tenants.

## Implications

- Denial is the default when authority cannot be established.
- Read, propose, approve, and execute are separate capabilities.
- Agent permissions are no broader than delegated human authority.
- Permission changes are auditable.
- Cross-tenant access requires explicit platform policy.
