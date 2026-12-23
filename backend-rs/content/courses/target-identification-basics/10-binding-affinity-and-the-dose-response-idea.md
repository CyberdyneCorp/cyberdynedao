
# Binding, affinity and the dose-response idea

For a target to be useful, a molecule must **bind** it selectively and tightly
enough. Binding is an equilibrium: drug (L) plus target (R) form a complex (LR).
The **dissociation constant** $K_d$ is the drug concentration at which half the
target is occupied; smaller $K_d$ means tighter binding (higher affinity).

At equilibrium the fraction of target bound follows a saturating curve in drug
concentration:

$$\theta = \frac{[L]}{[L] + K_d}$$

This is the same hyperbola as enzyme saturation and receptor occupancy — a
recurring shape across the field.

```mermaid
flowchart LR
  L["Drug (ligand)"] --> C["Complex L·R"]
  R["Target (receptor)"] --> C
  C -->|Kd| L
  C -->|Kd| R
  C --> EFF["Functional / phenotypic effect"]
```

For *functional* readouts (a cellular response rather than raw binding), the
dose–response is usually sigmoidal on a log-concentration axis, summarised by the
**EC50** (half-maximal effective concentration). The steepness is captured by a
**Hill coefficient**: values above 1 indicate cooperative, switch-like behaviour.

```plot
{"title": "Hill dose-response (cooperative binding, n=2)", "xLabel": "drug concentration (relative)", "yLabel": "fractional response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill response (EC50=3)", "color": "#2563eb"}]}
```

Affinity, selectivity and the shape of the dose–response together decide whether
a target is *pharmacologically* approachable — the bridge to druggability.

**Next:** test your understanding of the fundamentals.
