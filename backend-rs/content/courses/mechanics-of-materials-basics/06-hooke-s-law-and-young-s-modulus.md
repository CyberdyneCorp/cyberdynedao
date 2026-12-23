
# Hooke's law and Young's modulus

In the linear-elastic region stress is proportional to strain — **Hooke's law**:

$$\sigma = E\,\varepsilon.$$

The constant $E$ is **Young's modulus** (the elastic modulus), the *stiffness*
of the material: the slope of the elastic line on the stress-strain curve. It has
units of stress (GPa) because strain is dimensionless. Steel $E\approx 200$ GPa,
aluminium $\approx 70$ GPa, concrete $\approx 30$ GPa — steel is about three
times stiffer than aluminium for the same geometry.

```plot
{"title": "Hooke's law: stiffer materials have steeper lines", "xLabel": "strain epsilon (-)", "yLabel": "stress sigma (MPa)", "xRange": [0, 0.002], "yRange": [0, 400], "grid": true, "functions": [{"expr": "200000*x", "label": "steel E=200 GPa", "color": "#2563eb"}, {"expr": "70000*x", "label": "aluminium E=70 GPa", "color": "#16a34a"}]}
```

Combine Hooke's law with the definitions of stress and strain to get the
**axial deformation** of a uniform bar — the workhorse formula for stretch:

$$\delta = \frac{NL}{AE}.$$

Stiffness is geometry × material: the axial stiffness is $k = AE/L$, so a bar
behaves like a linear spring. Shear has its own version, $\tau = G\gamma$, with
**shear modulus** $G$. Hooke's law is the foundation of nearly everything that
follows — axial, torsion and bending all reduce to it locally.

**Next:** the sideways effect of stretching — Poisson's ratio.
