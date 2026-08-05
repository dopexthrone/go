# Novel claim lifecycle design

```text
Hypothesis(prediction, falsification)
  → BoundedExperiment(actions, resource limit, observation rule, stop condition)
  → Observation(experiment identity, match | falsifies | inconclusive)
  → OutcomeVerification(accepted | rejected | escalated)
```

The experiment controls are required before observation. An observation never
changes the hypothesis and must retain the exact experiment identity. A matching
observation accepts only after those controls and provenance validate; a
falsifying observation rejects; an inconclusive observation escalates with its
required next evidence or authority. No prior, model confidence, or unrecorded
retry can change the terminal result.

The first implementation remains pure domain and engine state. Evidence
acquisition, external execution, persistence, and authorization are deferred.
