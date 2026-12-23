
# Casting fundamentals

Casting pours molten metal into a mold cavity and lets it solidify. Sand
casting, investment casting and die casting differ in the mold, but the physics
is shared: fill the cavity completely, feed shrinkage, and control cooling so the
microstructure and dimensions come out right.

Solidification time scales with the part's volume-to-surface ratio. **Chvorinov's
rule** captures this:

$$t_s = B\left(\frac{V}{A}\right)^n$$

where $V/A$ is the casting modulus, $n \approx 2$, and $B$ is a mold constant.
Thick sections solidify last, so risers (feeders) must stay molten longer than
the part to feed shrinkage and avoid internal voids.

Liquid-to-solid shrinkage is typically a few percent (steel ~2.5-3% solidification
shrinkage plus ~7% liquid contraction), so patterns are oversized using a
**shrink rule**.

```plot
{"title": "Solidification time vs casting modulus (Chvorinov)", "xLabel": "V/A modulus (cm)", "yLabel": "solidification time (s)", "xRange": [0, 5], "yRange": [0, 250], "grid": true, "functions": [{"expr": "10*x^2", "label": "t_s = B(V/A)^2", "color": "#2563eb"}]}
```

Common defects: **porosity** (trapped gas or shrinkage), **misruns/cold shuts**
(metal froze before filling), and **hot tears** (cracks from restrained
contraction). Good gating, venting and riser design prevent most of them.

**Next:** reshaping solid metal by forming.
