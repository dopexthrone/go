# ResolutionPacket persistence design

```text
authoritative GraphState + dependency root
  → canonical dependency cone
  → validated ResolutionPacket
  → recommended | budget_stopped | escalated
  → canonical Git-backed JSON
  → exact reload
```

The graph, not the caller, determines the affected dependency cone. Every
packet retains the root it was derived from. The existing `ResolutionBudget`
records declared and consumed tokens, time, calls, and external cost; exact
exhaustion produces explicit stopped dimensions. A stopped packet cannot
recommend. Escalation cannot recommend and must name its required next evidence
or authority.

The source layer writes only engine-canonical bytes under
`.blueprint/resolution-packets/`. It has no database, provider selection,
external execution, or authority to make an escalated packet consequential.
