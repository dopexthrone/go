# Authoritative state

Use Git-backed Markdown files with TOML front matter as authoritative semantic source.

```text
.blueprint/
├── terms/
├── outcomes/
├── observations/
├── requirements/
├── decisions/
├── architecture/
├── invariants/
├── evaluations/
├── objectives/
└── executions/
```

SQLite is introduced later as a rebuildable query projection containing nodes, edges, decisions, evidence, action packets, and execution results.

Requirements:

- canonical file rendering;
- stable IDs and versions;
- deterministic ordering;
- no database-only meaning;
- every accepted mutation represented in Git;
- source files sufficient to rebuild the SQLite projection.
