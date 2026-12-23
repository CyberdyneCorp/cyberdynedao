
# Bending stress and the flexure formula

A bending moment $M$ makes one face of a beam stretch and the other compress.
Plane sections stay plane, so normal strain varies linearly across the depth,
zero on the **neutral axis** (the centroid). With Hooke's law this gives the
**flexure formula**:

$$\sigma = -\frac{M\,y}{I}, \qquad \sigma_{\max} = \frac{M\,c}{I} = \frac{M}{S},$$

where $y$ is distance from the neutral axis, $I$ the **second moment of area**,
$c$ the distance to the extreme fibre and $S=I/c$ the **section modulus**.
Bending stress is largest at the top and bottom fibres and zero at the centroid:

```plot
{"title": "Bending stress varies linearly across the depth", "xLabel": "distance from neutral axis y (mm)", "yLabel": "stress sigma (MPa)", "xRange": [-50, 50], "yRange": [-120, 120], "grid": true, "functions": [{"expr": "2.4*x", "label": "sigma = -M*y/I (sign per convention)", "color": "#2563eb"}]}
```

For a rectangle $b\times h$, $I=bh^3/12$ and $S=bh^2/6$ — depth $h$ matters far
more than width $b$, which is why beams are tall and I-sections push area to the
flanges.

```python
b, h = 0.05, 0.10      # m
I = b*h**3/12          # m^4
c = h/2
S = I/c
M = 5e3                # N*m
sigma_max = M*c/I/1e6
print(f"I = {I:.3e} m^4, S = {S:.3e} m^3, sigma_max = {sigma_max:.1f} MPa")
```

To make a beam stiffer and stronger in bending, increase $I$ (deepen it) — the
single highest-leverage move in beam design.

**Next:** the shear stress that accompanies bending.
