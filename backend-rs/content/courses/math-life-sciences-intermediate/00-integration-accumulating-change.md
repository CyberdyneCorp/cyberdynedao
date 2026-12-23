
# Integration: accumulating change

If the derivative answers "how fast?", the **integral** answers "how much in
total?". Integration is the inverse operation: it accumulates a rate over an
interval to give a net amount. The **definite integral**
$\int_a^b f(t)\,dt$ is the (signed) area under the curve $f$ between $t = a$ and
$t = b$.

This is everywhere in physiology and pharmacology. If $C(t)$ is the
concentration of a drug in plasma over time, the **AUC** (area under the curve),
$\int_0^\infty C(t)\,dt$, measures total systemic exposure and underpins
bioequivalence testing. If a population grows at rate $g(t)$, then
$\int_0^T g(t)\,dt$ is the total number added over $[0, T]$.

The **Fundamental Theorem of Calculus** ties the two operations together: if
$F'(t) = f(t)$, then $\int_a^b f(t)\,dt = F(b) - F(a)$. For example,
$\int_0^\infty C_0 e^{-k t}\,dt = \frac{C_0}{k}$ — the AUC of a single-dose,
first-order elimination curve is simply $C_0/k$.

```plot
{"title": "AUC: area under a drug concentration curve", "xLabel": "time (h)", "yLabel": "concentration", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t) = C0 e^(-k t); AUC = C0/k", "color": "#2563eb"}]}
```

**Next:** vectors and matrices for structured populations.
