
# Non-bonded interactions: van der Waals and electrostatics

Atoms that are not directly bonded still interact. These **non-bonded** terms
dominate intermolecular forces, packing and binding, and are the most expensive
part of a force-field evaluation because they scale with pairs of atoms.

**Van der Waals** interactions combine short-range Pauli repulsion with longer-range
dispersion attraction, captured by the **Lennard-Jones** potential:
$$E_{LJ}(r) = 4\varepsilon\left[\left(\frac{\sigma}{r}\right)^{12} - \left(\frac{\sigma}{r}\right)^{6}\right]$$
with well depth $\varepsilon$ and collision diameter $\sigma$. **Electrostatics**
use Coulomb's law between partial atomic charges, $E_{elec} = \frac{q_i q_j}{4\pi\varepsilon_0 r}$,
decaying slowly as $1/r$ — which is why long-range methods like **Particle Mesh
Ewald** are needed for periodic systems.

```mermaid
flowchart LR
  NB["Non-bonded terms"] --> VDW["Van der Waals (Lennard-Jones)"]
  NB --> ELEC["Electrostatics (Coulomb)"]
  VDW --> REP["r^-12 repulsion"]
  VDW --> DISP["r^-6 dispersion"]
  ELEC --> PME["Long range: Particle Mesh Ewald"]
```

The Lennard-Jones curve has a minimum at $r = 2^{1/6}\sigma$ and rises steeply at
short range. A scaled version shows the characteristic well and the hard wall:

```plot
{"title": "Lennard-Jones potential", "xLabel": "distance r (scaled)", "yLabel": "energy (relative)", "xRange": [0.9, 3], "yRange": [-1.2, 2], "grid": true, "functions": [{"expr": "4*((1/x)^12 - (1/x)^6)", "label": "repulsion + dispersion", "color": "#dc2626"}]}
```

**Next:** when force fields are enough and when you need quantum mechanics.
