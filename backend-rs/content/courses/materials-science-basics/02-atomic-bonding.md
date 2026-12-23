
# Atomic bonding

Properties begin at the bond. How atoms share or trade electrons sets stiffness,
melting point and conductivity. The **primary** (strong) bonds are:

- **Ionic** — electrons transferred (Na⁺Cl⁻); strong, non-directional, brittle,
  insulating.
- **Covalent** — electrons shared and **directional** (diamond, Si); very stiff
  and hard.
- **Metallic** — a shared "sea" of delocalised electrons; ductile and
  conductive.

Plus weaker **secondary** bonds (van der Waals, hydrogen) that hold polymer
chains together.

A bond is captured by an **interatomic potential** $U(r)$: short-range
repulsion plus longer-range attraction, with a minimum at the equilibrium
spacing $r_0$. The **force** is $F = -dU/dr$, and the curvature at $r_0$ sets the
material's **stiffness** (Young's modulus). A deeper, narrower well means a
stiffer, higher-melting material.

```plot
{"title": "Lennard-Jones interatomic potential U(r)", "xLabel": "separation r (relative)", "yLabel": "energy U (relative)", "xRange": [0.9, 2.5], "yRange": [-1.3, 1.5], "grid": true, "functions": [{"expr": "1/x^12 - 2/x^6", "label": "U(r) = (1/r)^12 - 2(1/r)^6", "color": "#2563eb"}]}
```

The minimum at $r \approx 1$ is the equilibrium bond length; pulling atoms apart
(right) costs energy until the bond breaks, while pushing them together (left)
is strongly resisted.

**Next:** how bonded atoms stack into ordered crystals.
