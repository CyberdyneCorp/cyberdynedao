# Permeability: Caco-2, PAMPA and predictive models

Permeability is how readily a molecule crosses a membrane — the rate-limiting
step in absorption once a drug has dissolved. Two assays dominate.

**Caco-2** uses a monolayer of human colon-derived cells grown on a porous
filter; it expresses transporters and tight junctions, so it captures both
passive diffusion and active transport / efflux. **PAMPA** (Parallel Artificial
Membrane Permeability Assay) is a cell-free lipid membrane measuring *passive*
permeability only — cheaper and higher-throughput.

The readout is **apparent permeability**:

$$P_{app} = \frac{1}{A \cdot C_0}\cdot\frac{dQ}{dt}$$

where $\frac{dQ}{dt}$ is the transport rate, $A$ the membrane area and $C_0$ the
initial donor concentration. High $P_{app}$ (> ~10⁻⁶ cm/s) predicts good
absorption.

```mermaid
flowchart LR
  D[Donor side] -->|passive| M[Membrane / cells]
  M --> R[Receiver side]
  M -->|efflux P-gp| D
```

Comparing apical-to-basolateral vs basolateral-to-apical flux gives an **efflux
ratio**; a ratio > 2 flags **P-glycoprotein (P-gp)** efflux, a common reason a
permeable molecule still absorbs poorly. In-silico models predict $\log P_{app}$
from descriptors (PSA, logD, H-bonding), enabling virtual screening.

**Next:** enzyme kinetics of metabolism.
