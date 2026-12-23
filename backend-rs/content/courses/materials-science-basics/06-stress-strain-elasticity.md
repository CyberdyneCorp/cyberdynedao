
# Stress, strain & elasticity

Apply a load and a material deforms. We normalise force by area and elongation
by length so the description is geometry-independent.

- **Engineering stress:** $\sigma = F/A_0$ (Pa or MPa).
- **Engineering strain:** $\varepsilon = \Delta L / L_0$ (dimensionless).

In the small-strain **elastic** regime, deformation is reversible and **linear**
— this is **Hooke's law**:

$$\sigma = E\,\varepsilon,$$

where $E$ is **Young's modulus** (stiffness, GPa). Stretching along one axis also
contracts the transverse directions; the ratio is **Poisson's ratio**
$\nu = -\varepsilon_\text{lat}/\varepsilon_\text{axial}$ (≈ 0.3 for most metals).
Shear has its own law $\tau = G\gamma$, with $G = E/[2(1+\nu)]$.

The elastic line is steep and straight — its slope *is* $E$. Steel ($E\approx
200$ GPa) climbs far faster in stress than aluminium ($\approx 70$ GPa) for the
same strain:

```plot
{"title": "Elastic stress-strain: slope = Young's modulus E", "xLabel": "strain ε", "yLabel": "stress σ (MPa)", "xRange": [0, 0.002], "yRange": [0, 400], "grid": true, "functions": [{"expr": "200000*x", "label": "steel, E = 200 GPa", "color": "#2563eb"}, {"expr": "70000*x", "label": "aluminium, E = 70 GPa", "color": "#dc2626"}]}
```

$E$ is set by bond stiffness (the curvature of $U(r)$) and is barely changed by
processing — unlike strength, which we can tune dramatically.

**Next:** reading the full mechanical story off a tensile test.
