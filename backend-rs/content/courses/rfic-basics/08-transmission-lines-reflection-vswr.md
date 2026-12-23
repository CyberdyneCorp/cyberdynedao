# Transmission lines: reflection & VSWR

A **transmission line** (coax, microstrip, on-chip line) carries a wave with a
**characteristic impedance** $Z_0$ set by its geometry — not its length. As long
as it is terminated in $Z_0$, the wave is fully absorbed and the line is
"invisible".

Terminate in anything else and part of the wave **reflects**, with coefficient
$\Gamma = (Z_L - Z_0)/(Z_L + Z_0)$. Forward and reflected waves interfere to form
a **standing wave** — peaks and nulls fixed in space. We summarise its severity
with the **voltage standing-wave ratio**:

$$\text{VSWR} = \frac{1 + |\Gamma|}{1 - |\Gamma|}.$$

A perfect match is $\text{VSWR} = 1{:}1$ ($\Gamma = 0$); a total reflection is
$\infty{:}1$. Practical specs are often $\le 1.5{:}1$ or $2{:}1$.

The plot shows the standing-wave envelope $|V| = |1 + \Gamma e^{-j2\beta x}|$ along
a mismatched line: ripple between a max of $1+|\Gamma|$ and a min of $1-|\Gamma|$,
spaced every half wavelength.

```plot
{"title": "Standing wave on a mismatched line (Γ = 0.4)", "xLabel": "distance from load (λ)", "yLabel": "|V| (normalized)", "xRange": [0, 1.5], "yRange": [0, 1.6], "functions": [{"expr": "sqrt(1 + 0.4^2 + 2*0.4*cos(4*pi*x))", "label": "|V| envelope", "color": "#2563eb"}], "points": [{"x": 0, "y": 1.4, "label": "max = 1+|Γ|", "color": "#dc2626", "size": 6}, {"x": 0.25, "y": 0.6, "label": "min = 1−|Γ|", "color": "#16a34a", "size": 6}]}
```

A useful trick falls out of this: a **quarter-wave line** transforms impedance as
$Z_{\text{in}} = Z_0^2 / Z_L$ — the basis of many matching networks.

**Next:** turning reactive components into matching with resonant tanks.
