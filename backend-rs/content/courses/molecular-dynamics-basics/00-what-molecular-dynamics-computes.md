
# What molecular dynamics computes

Molecular dynamics (MD) follows the motion of a collection of atoms by solving
**Newton's second law** for every particle:

$$m_i \frac{d^2 \mathbf{r}_i}{dt^2} = \mathbf{F}_i = -\nabla_i U(\mathbf{r}_1,\dots,\mathbf{r}_N).$$

The force on atom $i$ is minus the gradient of a **potential energy function**
$U$ that depends on all atomic positions. Given positions and velocities at one
instant, MD advances them by a tiny **time step** $\Delta t$ (typically $1$–$2$
femtoseconds) and repeats millions of times. The output is a **trajectory**: the
positions and velocities as a function of time, from which thermodynamic and
kinetic properties are extracted by averaging.

MD treats nuclei as classical point masses moving on a single potential energy
surface — the **Born–Oppenheimer** approximation lets us separate fast electrons
from slow nuclei. Tools like GROMACS, NAMD, LAMMPS, OpenMM and AMBER implement
this loop efficiently on GPUs.

The number of integration steps grows linearly with the physical time you want
to simulate:

```plot
{"title": "Steps required vs simulated time (dt = 2 fs)", "xLabel": "simulated time (ns)", "yLabel": "steps (millions)", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "0.5*x", "label": "steps = t / dt", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  POS["Positions & velocities"] --> FORCE["Compute forces F = -grad U"]
  FORCE --> INT["Integrate one step dt"]
  INT --> POS
  INT --> TRAJ["Save trajectory frame"]
```

**Next:** the potential energy surface and what a force field is.
