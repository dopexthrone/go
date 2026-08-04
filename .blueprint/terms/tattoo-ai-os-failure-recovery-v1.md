+++
id = "tattoo-ai-os.failure-recovery"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Failure recovery

A defined process for detecting an incomplete, failed, duplicated,
contradictory, or partially executed operation and returning the affected
workflow to a safe, known, and auditable state.

## Exclusions

- Blind retry.
- Suppressing an error.
- Marking a failed operation successful.
- Deleting contradictory evidence.
- Assuming external systems rolled back automatically.
- Manual repair with no audit record.

## Implications

- Recovery is defined before consequential execution where practical.
- Repeated attempts do not compound side effects.
- Partial external effects remain represented.
- Unrecoverable conditions escalate rather than loop indefinitely.
- Recovery produces audit evidence.
