
# Loads and static stress

A machine element must first survive its **static** (steadily applied) loads.
Loads come as **axial** force, **bending** moment, **torsion** and **transverse
shear** — often several at once. Each produces a characteristic stress:

$$\sigma_{\text{axial}} = \frac{F}{A}, \quad
\sigma_{\text{bend}} = \frac{M c}{I}, \quad
\tau_{\text{tor}} = \frac{T r}{J}, \quad
\tau_{\text{shear}} = \frac{V Q}{I t}.$$

Within linear elasticity you **superpose** these at a point, then combine them
into an equivalent stress (von Mises) to compare with the material strength. The
key design insight: stress, not force, is what the material feels, so the same
load is dangerous in a thin section and harmless in a stout one.

```plot
{"title": "Bending stress vs applied moment (rect 20x40 mm)", "xLabel": "moment M (N*m)", "yLabel": "max stress sigma (MPa)", "xRange": [0, 200], "yRange": [0, 200], "grid": true, "functions": [{"expr": "0.9375*x", "label": "sigma = M c / I", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  L["Applied loads"] --> AX["Axial -> F/A"]
  L --> BD["Bending -> Mc/I"]
  L --> TO["Torsion -> Tr/J"]
  AX --> SP["Superpose at a point"]
  BD --> SP
  TO --> SP
  SP --> VM["Equivalent (von Mises) stress"]
```

Steady loads are only the start: most real machines see **fluctuating** loads,
which is why fatigue dominates later lessons.

**Next:** turning strength into a safe size — the factor of safety.
