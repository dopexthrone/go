# Compiler pipeline

```text
parse semantic source
→ validate schemas
→ resolve semantic terms
→ preserve unresolved holes
→ build typed graph
→ calculate dependency closure
→ detect contradictions
→ back-engineer outcomes
→ compile decisions
→ derive build objectives
→ compile bounded action packets
→ invoke Codex through the native environment
→ validate candidate changes
→ accept or reject Git state
```

The compiler is one executable assembled from replaceable compile-time passes.

```rust
pub trait CompilerPass {
    fn id(&self) -> PassId;

    fn execute(
        &self,
        input: &CompilationState,
        context: &CompilerContext,
    ) -> Result<PassOutput, PassError>;
}
```

Do not create a dynamic plugin ABI until multiple real pass implementations demonstrate stable boundaries.
