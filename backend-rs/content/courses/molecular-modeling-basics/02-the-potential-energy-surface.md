
# The potential energy surface

Every set of coordinates has an **energy**. Mapping energy as a function of all
atomic positions gives the **potential energy surface (PES)**, $E(\mathbf{r})$.
The PES is the central object of molecular modeling: low-energy points are stable
geometries and high-energy points are strained or transient.

Special points matter. A **local minimum** is a stable conformer — the gradient
$\nabla E = 0$ and all curvatures are positive. The **global minimum** is the most
stable arrangement. A **saddle point** (a maximum along one direction, minimum in
the rest) is a **transition state** linking two minima; its height above a minimum
is an **energy barrier**. The Born–Oppenheimer approximation lets us treat $E$ as a
function of nuclear positions because electrons relax almost instantly.

```mermaid
flowchart LR
  PES["Potential energy surface E(r)"] --> MIN["Minima = stable conformers"]
  PES --> TS["Saddle points = transition states"]
  MIN --> GLOB["Global minimum"]
  TS --> BAR["Barrier height between minima"]
```

A one-dimensional slice along a torsion shows the idea: two wells (gauche/anti
conformers) separated by a barrier. A simple cosine model of a dihedral term
captures the periodicity of such a slice:

```plot
{"title": "Torsional energy slice through the PES", "xLabel": "dihedral angle (scaled)", "yLabel": "relative energy", "xRange": [0, 7], "yRange": [-1.2, 1.2], "grid": true, "functions": [{"expr": "cos(2*x)", "label": "two-fold torsion: wells and barriers", "color": "#dc2626"}]}
```

**Next:** the force-field terms that let us compute that energy cheaply.
