+++
id = "tattoo-ai-os.human-approval"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Human approval

An attributable and intentional authorization by a currently permitted human
actor for one specific proposed action, based on a sufficiently complete
presentation of its scope, target, consequences, and relevant evidence.

## Exclusions

- Silence or failure to reject.
- A general setting enabling automation.
- Approval of one action applied to a changed action.
- An AI prediction that the human would approve.
- A click without identifying the authorized action.
- Approval by a person lacking required permission.

## Implications

- Any material action change invalidates prior approval.
- Approval may expire.
- Approval and execution are independently recorded.
- The approver has authority at approval time.
- High-consequence actions may require stronger or multiple approvals.
