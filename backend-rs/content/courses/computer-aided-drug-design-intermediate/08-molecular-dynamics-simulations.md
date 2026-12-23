
# Molecular dynamics simulations

Docking usually treats the receptor as rigid, but proteins **breathe**.
**Molecular dynamics (MD)** integrates Newton's equations of motion,
$$\mathbf{F}_i = m_i \frac{d^2 \mathbf{r}_i}{dt^2} = -\nabla_i U,$$
where the potential $U$ comes from a **force field** (AMBER, CHARMM, OPENMM /
GROMACS engines) with bonded and non-bonded terms. Femtosecond time steps
($\sim 2\,\mathrm{fs}$) are accumulated over nanoseconds-to-microseconds to
sample conformations.

In CADD, MD refines docked complexes, reveals **cryptic pockets**, generates
receptor **ensembles** for ensemble docking, and assesses complex **stability**
via RMSD/RMSF. Explicit solvent and periodic boundary conditions make it
expensive, but GPU acceleration and enhanced sampling (metadynamics, replica
exchange) extend reach.

```mermaid
flowchart LR
  INIT["System + solvent + force field"] --> EQ["Energy minimise & equilibrate"]
  EQ --> PROD["Production MD (ns-us)"]
  PROD --> ANA["Analyse RMSD / RMSF / pockets"]
  ANA --> ENS["Conformational ensemble"]
```

Complex RMSD typically rises then plateaus as the structure relaxes to a stable
basin — a hallmark of an equilibrated trajectory:

```plot
{"title": "Backbone RMSD vs simulation time", "xLabel": "time (ns)", "yLabel": "RMSD (Angstrom)", "xRange": [0, 10], "yRange": [0, 4], "grid": true, "functions": [{"expr": "3*x/(1+x)", "label": "relax then plateau", "color": "#2563eb"}]}
```

**Next:** computing binding free energies rigorously.
