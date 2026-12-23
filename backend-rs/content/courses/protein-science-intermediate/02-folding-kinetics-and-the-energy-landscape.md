
# Folding kinetics and the energy landscape

**Levinthal's paradox** notes that a chain cannot find its native state by
random search — the conformational space is astronomically large, yet folding
takes microseconds to seconds. The resolution is the **folding funnel**: the
energy landscape is biased toward the native state, so many downhill routes
converge. Folding is guided, not blind.

Kinetically, small proteins often fold in a single exponential phase through a
rate-limiting **transition state**. **Phi-value analysis** probes which contacts
are formed at that transition state by measuring how point mutations change both
stability and folding rate. In cells, **molecular chaperones** (Hsp70,
GroEL/GroES) prevent misfolding and aggregation.

```mermaid
flowchart TB
  U["Unfolded ensemble"] --> TS["Transition state"]
  TS --> N["Native"]
  U -.->|"chaperones prevent"| AGG["Misfolded / aggregated"]
```

A two-state folding reaction relaxes to equilibrium exponentially with an
observed rate $k_{obs} = k_f + k_u$; the approach to the folded population looks
like a first-order rise:

```plot
{"title": "Approach to folded population", "xLabel": "time (relative)", "yLabel": "fraction native", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "1 - exp(-k t)", "color": "#2563eb"}]}
```

**Next:** proteins are not static — conformational dynamics.
