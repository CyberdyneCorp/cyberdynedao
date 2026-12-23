
# The binding equilibrium and Kd

Drug action almost always begins with a reversible association between a protein
**receptor** $R$ and a small-molecule **ligand** $L$:

$$R + L \rightleftharpoons RL$$

At equilibrium the **dissociation constant** measures how readily the complex
falls apart:

$$K_d = \frac{[R][L]}{[RL]} = \frac{k_{off}}{k_{on}}$$

A *small* $K_d$ means a *tight* binder. $K_d$ has units of concentration, and a
useful intuition is that it equals the free-ligand concentration at which the
receptor is **half-occupied**. The fractional occupancy follows the Langmuir
isotherm:

$$\theta = \frac{[L]}{K_d + [L]}$$

```plot
{"title": "Fractional occupancy vs free ligand (Kd = 1)", "xLabel": "[L] / Kd", "yLabel": "occupancy θ", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "θ = [L]/([L]+Kd)", "color": "#2563eb"}]}
```

Typical drug affinities span $K_d \approx 10^{-6}$ M (micromolar, weak) down to
$10^{-9}$ M (nanomolar, strong) and beyond. Enzyme inhibitors are often reported
as $K_i$, the same idea for an inhibitor competing with substrate.

**Next:** turning Kd into a binding free energy.
