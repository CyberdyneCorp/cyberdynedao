
# Ab initio & QM/MM molecular dynamics

When chemistry changes — bonds break, charges transfer, electrons matter —
classical force fields fail. **Ab initio MD (AIMD)** computes forces directly
from electronic structure each step. **Born–Oppenheimer MD** solves the
electronic problem to self-consistency before moving the nuclei;
**Car–Parrinello MD** instead propagates fictitious electronic degrees of freedom
alongside the nuclei to avoid the full SCF each step. AIMD is accurate but limited
to small systems and short times.

**QM/MM** combines both worlds: a small **quantum region** (an enzyme active site,
a reacting solute) is treated with DFT or a wavefunction method, while the
surrounding protein and solvent use a classical force field. The coupling handles
electrostatics across the boundary and "link atoms" cap cut bonds. QM/MM is the
standard for **enzyme reaction mechanisms** and is often paired with umbrella
sampling to get reaction free-energy barriers.

Accuracy and cost rise together with the size of the quantum region — the central
QM/MM trade-off:

```plot
{"title": "QM/MM cost vs quantum-region size", "xLabel": "QM atoms (x10)", "yLabel": "relative cost", "xRange": [1, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "0.1*x^3", "label": "QM cost scales steeply", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  SYS["Full system"] --> QM["QM region: DFT (active site)"]
  SYS --> MM["MM region: force field"]
  QM --> CPL["Coupling + link atoms"]
  MM --> CPL
  CPL --> RXN["Reaction mechanism & barrier"]
```

**Next:** check your mastery of advanced MD methods.
