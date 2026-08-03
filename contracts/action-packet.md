# Bounded action packet

A Codex action packet contains:

- objective;
- governing semantic term versions;
- source outcomes and proof obligations;
- applicable compiled decisions;
- affected architecture nodes;
- required interfaces;
- allowed paths;
- forbidden paths;
- invariants;
- explicit non-goals;
- required commands;
- acceptance tests;
- known non-blocking holes;
- context artifact hash;
- execution budget.

Codex may produce a candidate patch only inside this boundary.

The action packet must be immutable for an execution.
