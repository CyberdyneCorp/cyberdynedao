
# Acid-base equilibria & buffers

Most aqueous analysis happens at a controlled **pH**, defined as
$\text{pH}=-\log_{10}[\text{H}^+]$. Water self-ionises with
$K_w=[\text{H}^+][\text{OH}^-]=1.0\times10^{-14}$ at 25 °C, so neutral is
pH 7. A weak acid HA dissociates with

$$K_a=\frac{[\text{H}^+][\text{A}^-]}{[\text{HA}]}, \qquad \text{p}K_a=-\log_{10}K_a.$$

A **buffer** — a weak acid with its conjugate base — resists pH change. The
**Henderson-Hasselbalch** equation gives its pH:

$$\text{pH}=\text{p}K_a+\log_{10}\frac{[\text{A}^-]}{[\text{HA}]}.$$

Buffering is strongest when $[\text{A}^-]\approx[\text{HA}]$, i.e. near
pH $=\text{p}K_a$. A titration curve makes this visible: the steep jump is the
equivalence point, and the flat region around $\text{p}K_a$ is the buffer zone:

```plot
{"title": "Weak-acid titration curve (sigmoidal)", "xLabel": "fraction of base added", "yLabel": "pH", "xRange": [0, 10], "yRange": [2, 12], "grid": true, "functions": [{"expr": "4.7 + 4/(1+exp(-(x-5)))", "label": "pH vs titrant", "color": "#2563eb"}]}
```

Choosing a buffer means matching $\text{p}K_a$ to the target pH and providing
enough **capacity** (concentration) to absorb the protons released during the
analysis.

**Next:** the partition principle behind every separation.
