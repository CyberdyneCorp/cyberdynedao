
# The density approach and SIMP

A true 0/1 material-or-void choice per element makes the problem combinatorial and
intractable. The **density approach** relaxes it: each element $e$ gets a
continuous **design density** $\rho_e \in [0,1]$, and we interpolate its stiffness
between void and solid.

The dominant interpolation is **SIMP** (Solid Isotropic Material with
Penalisation). The element Young's modulus is

$$E_e(\rho_e) = E_{\min} + \rho_e^{\,p}\,(E_0 - E_{\min}),$$

with penalisation exponent $p \ge 3$ and a tiny $E_{\min}$ to keep the stiffness
matrix non-singular. The exponent makes intermediate (grey) densities *inefficient*
— a half-dense element costs half the volume but delivers only $0.5^3 = 0.125$ of
the stiffness — so the optimiser is pushed toward crisp 0/1 designs.

```plot
{"title": "SIMP penalisation: stiffness vs density", "xLabel": "density rho", "yLabel": "E/E0", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "linear (p=1)", "color": "#2563eb"}, {"expr": "x^3", "label": "SIMP p=3", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  R["Density field rho_e in [0,1]"] --> I["SIMP: E = Emin + rho^p (E0 - Emin)"]
  I --> K["Element stiffness ke"]
  K --> G["Global K, solve K u = F"]
```

**Next:** compliance minimisation with a volume constraint.
