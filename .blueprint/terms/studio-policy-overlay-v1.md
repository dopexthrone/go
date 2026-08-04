+++
id = "blueprint.studio-policy-overlay"
version = 1
status = "locked"
scope = ["blueprint-compiler-m11", "blueprint-compiler-m12"]
+++

# Studio policy overlay

An explicit studio-specific configuration and policy layer applied over shared
capability structure without changing the shared compiler contract or creating
an unrecorded custom fork.

## Exclusions

- Silent policy inference from provider data.
- Copying one studio's overlay into another studio.
- Using an overlay to bypass permission, approval, or validation gates.

## Implications

- Shared capability and studio policy remain separately traceable.
- Policy changes create new versioned state and may invalidate dependent decisions.
- One-off exceptions remain explicit rather than becoming shared defaults.
