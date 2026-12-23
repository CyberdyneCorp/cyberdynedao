
# Mean stress: Goodman, Gerber, Soderberg

Fatigue depends on both the alternating stress $\sigma_a$ and the mean stress
$\sigma_m$. A positive (tensile) mean stress reduces life. The **mean-stress
criteria** draw a safe envelope on the $\sigma_m$-$\sigma_a$ plane:

$$\text{Goodman:}\ \frac{\sigma_a}{S_e}+\frac{\sigma_m}{S_{ut}}=\frac{1}{n}, \quad
\text{Soderberg:}\ \frac{\sigma_a}{S_e}+\frac{\sigma_m}{S_y}=\frac{1}{n},$$

with **Gerber** using a parabola, $\frac{n\sigma_a}{S_e}+\left(\frac{n\sigma_m}{S_{ut}}\right)^2=1$.
Goodman (a straight line to $S_{ut}$) is the common, slightly conservative design
choice; Soderberg (to $S_y$) is most conservative; Gerber best fits ductile data.

```plot
{"title": "Goodman line: safe sigma_a vs sigma_m (Se=200, Sut=700)", "xLabel": "mean stress sigma_m (MPa)", "yLabel": "alternating stress sigma_a (MPa)", "xRange": [0, 700], "yRange": [0, 220], "grid": true, "functions": [{"expr": "200*(1 - x/700)", "label": "Goodman boundary (n=1)", "color": "#dc2626"}]}
```

```python
def goodman_n(sa, sm, Se, Sut):
    return 1.0/(sa/Se + sm/Sut)

Se, Sut = 200.0, 700.0
sa, sm = 90.0, 120.0              # MPa
n = goodman_n(sa, sm, Se, Sut)
print(f"factor of safety (Goodman) = {n:.2f}")
```

A point inside the line is safe; on it, $n=1$. These criteria convert a
fluctuating stress state into a single factor of safety against fatigue.

**Next:** applying it to a rotating shaft.
