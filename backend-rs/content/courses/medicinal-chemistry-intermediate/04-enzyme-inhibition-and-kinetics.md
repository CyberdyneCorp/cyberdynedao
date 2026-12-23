
# Enzyme inhibition and kinetics

Many drugs are **enzyme inhibitors**. To design them you must understand enzyme
kinetics. Most enzymes obey **Michaelis–Menten** kinetics: initial velocity rises
with substrate then saturates,

$$v = \frac{V_{max}\,[S]}{K_m + [S]},$$

where $K_m$ (the [S] giving half $V_{max}$) reflects substrate affinity and
$V_{max} = k_{cat}[E]$ the catalytic ceiling.

Inhibitors act by distinct **modes**:

- **Competitive** — binds the active site, competes with substrate; raises
  apparent $K_m$, $V_{max}$ unchanged (outcompeted by excess substrate).
- **Non-competitive / mixed** — binds elsewhere (allosteric); lowers $V_{max}$.
- **Uncompetitive** — binds only the enzyme–substrate complex.
- **Irreversible / covalent** — forms a permanent bond (e.g. aspirin acetylating
  COX); potency is measured by $k_{inact}/K_I$, not a simple $K_i$.

The hyperbolic Michaelis–Menten curve underlies all of this — half-saturation at
$[S]=K_m$:

```plot
{"title": "Michaelis-Menten kinetics (Km = 2)", "xLabel": "[S]", "yLabel": "velocity v", "xRange": [0, 20], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  E["Enzyme"] --> COMP["Competitive: active site, Km up"]
  E --> NONC["Non-competitive: allosteric, Vmax down"]
  E --> UNC["Uncompetitive: binds ES only"]
  E --> COV["Irreversible/covalent: kinact/KI"]
```

**Next:** what the body does to the drug — ADME.
