# Impedance matching & the Smith chart

Maximum power transfers from source to load when the load impedance is the
**complex conjugate** of the source. For a real $50\,\Omega$ system that means
presenting $50\,\Omega$ at every interface. A mismatch reflects power and
ripples the gain.

We quantify the mismatch with the **reflection coefficient**

$$\Gamma = \frac{Z_L - Z_0}{Z_L + Z_0},$$

where $Z_0$ is the reference (usually $50\,\Omega$). $\Gamma = 0$ is a perfect
match; $|\Gamma| = 1$ is total reflection (open or short).

The **Smith chart** is the RF designer's slide rule: it plots every possible
$\Gamma$ inside the unit circle and overlays the impedance grid, so adding a
series inductor or shunt capacitor becomes a *move along an arc*. Matching = find
a path from the load to the centre ($\Gamma = 0$).

The plot shows $|\Gamma|$ for a purely resistive load swept around $50\,\Omega$:
the null at $50\,\Omega$ is the match; either side reflects.

```plot
{"title": "Reflection magnitude |Γ| vs load resistance (Z₀ = 50 Ω)", "xLabel": "load resistance R_L (Ω)", "yLabel": "|Γ|", "xRange": [1, 250], "yRange": [0, 1], "functions": [{"expr": "sqrt((x-50)^2)/(x+50)", "label": "|Γ| = |R_L−50|/(R_L+50)", "color": "#2563eb"}], "points": [{"x": 50, "y": 0, "label": "perfect match (Γ = 0)", "color": "#16a34a", "size": 7}, {"x": 200, "y": 0.6, "label": "4:1 mismatch", "color": "#dc2626", "size": 6}]}
```

Most RF blocks are specified by their **match** ($S_{11}$, $S_{22}$) as much as
their gain — a mismatched LNA can ring, lose gain or oscillate.

**Next:** the matrix that describes any RF two-port — S-parameters.
