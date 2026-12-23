
# Combined loading and pressure vessels

Real members rarely see a single action: a bracket may carry axial force,
bending and torsion together. Within linear elasticity, **superpose** the stress
contributions at a point, then transform to find principal stresses:

$$\sigma = \frac{N}{A} \pm \frac{M c}{I}, \qquad \tau = \frac{T r}{J} + \frac{V Q}{I t}.$$

A canonical case is the **thin-walled pressure vessel** (wall thickness
$t \ll r$). A cylinder under internal pressure $p$ develops a **hoop** (or
circumferential) stress twice the **longitudinal** stress:

$$\sigma_\theta = \frac{p r}{t}, \qquad \sigma_z = \frac{p r}{2 t}.$$

That 2:1 ratio is why cylindrical tanks split along their length, and why end
caps and welds are oriented accordingly.

```plot
{"title": "Hoop and longitudinal stress vs pressure (r/t = 50)", "xLabel": "internal pressure p (MPa)", "yLabel": "stress (MPa)", "xRange": [0, 5], "yRange": [0, 260], "grid": true, "functions": [{"expr": "50*x", "label": "hoop sigma_theta = p r / t", "color": "#dc2626"}, {"expr": "25*x", "label": "longitudinal sigma_z = p r / 2t", "color": "#2563eb"}]}
```

```python
p, r, t = 2e6, 0.5, 0.01     # Pa, m, m
hoop = p*r/t/1e6
longi = p*r/(2*t)/1e6
print(f"hoop = {hoop:.1f} MPa, longitudinal = {longi:.1f} MPa")
```

Spheres halve the stress again ($\sigma=pr/2t$ everywhere), which is why
high-pressure storage vessels are spherical.

**Next:** instability of slender members — column buckling.
