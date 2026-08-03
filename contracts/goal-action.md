# `/goal` action contract

`/goal` accepts a natural-language desired outcome.

It must not immediately generate code.

It performs:

1. store the source statement;
2. identify decision-bearing phrases;
3. resolve known semantic terms;
4. create semantic holes for unresolved meanings;
5. derive candidate proof obligations;
6. identify evidence required to trust the outcome;
7. generate failure and counterexample states;
8. connect affected possibility-space nodes;
9. return the highest-value blocking questions;
10. stop before implementation while blocking holes remain.

Output:

```text
GoalCompilation
├── source goal
├── governing term versions
├── outcome definition
├── proof obligations
├── invariants
├── failure states
├── semantic holes
├── assumptions
├── affected nodes
├── evidence requirements
└── next questions
```
