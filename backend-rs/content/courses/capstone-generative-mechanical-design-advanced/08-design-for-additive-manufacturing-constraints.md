
# Design for additive manufacturing constraints

An optimized geometry is worthless if it cannot be printed. **DfAM** folds the
process physics into the optimization and the final CAD so the part comes off the
build plate sound.

Key constraints:

- **Overhang / self-support angle** — surfaces shallower than a critical angle
  (typically $\theta_c \approx 45^\circ$ from horizontal in metal PBF) need
  supports. Overhang constraints can be added directly to topology optimization
  (e.g. the AM filter) so members stay self-supporting.
- **Minimum feature size and gap** — set by beam/nozzle and powder removal; the
  filter radius $r_{\min}$ enforces it.
- **Trapped powder / resin** — closed internal voids must have drain holes;
  lattices help.
- **Anisotropy** — layer bonding makes the build (Z) direction weaker; FEA should
  use orthotropic properties oriented to the build.
- **Residual stress and distortion** — fast thermal gradients in metal PBF warp
  parts; orientation and supports manage it.

```mermaid
flowchart TB
  GEO["Optimized geometry"] --> ORI["Choose build orientation"]
  ORI --> OH{"overhang < theta_c?"}
  OH -->|yes| SUP["Add supports / redesign"]
  OH -->|no| FEAT
  SUP --> FEAT{"features > min size?"}
  FEAT -->|no| FIX["Thicken / merge"]
  FEAT -->|yes| DRAIN["Add powder drains"]
  DRAIN --> READY["Build-ready"]
```

```python
import numpy as np

def needs_support(normals_z, theta_c_deg=45.0):
    # Flag downward faces shallower than the self-support angle.
    nz = np.asarray(normals_z)                 # z-component of face normal
    angle = np.degrees(np.arcsin(np.clip(-nz, -1, 1)))  # overhang angle
    return (nz < 0) & (angle < theta_c_deg)

print(needs_support([-0.9, -0.2, 0.5]))  # steep ok, shallow needs support
```

Orientation also affects surface finish, support volume and cost — a small
optimization in itself.

**Next:** verifying the final printed part.
