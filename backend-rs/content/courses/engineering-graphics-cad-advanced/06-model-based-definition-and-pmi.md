
# Model-based definition and PMI

**Model-Based Definition (MBD)** makes the **3D model the authoritative source**
of design data — dimensions, GD&T, notes and materials live *on the model* as
**Product and Manufacturing Information (PMI)**, governed by ASME Y14.41 and
ISO 16792. The 2D drawing becomes optional; downstream CAM, CMM and inspection
consume the model directly.

Benefits compound through the digital thread: a single source of truth removes
drawing/model mismatches, machine-readable **semantic PMI** drives automated
inspection and toolpaths, and exchange happens via neutral formats — **STEP
AP242** (which carries semantic PMI), **3D PDF**, **JT** and **QIF** for quality
data.

```mermaid
flowchart LR
  MBD["3D model + semantic PMI"] --> CAM["CAM toolpaths"]
  MBD --> CMM["CMM / inspection"]
  MBD --> SUP["Supplier (STEP AP242 / 3D PDF)"]
  MBD --> QIF["QIF quality data exchange"]
  MBD --> PLM["PLM digital thread"]
```

Maturity matters: **presentation** PMI is human-readable annotation only;
**representation (semantic)** PMI is machine-interpretable, linked to the faces it
controls, and is what unlocks automation. Adoption reduces interpretation errors
and cycle time, with returns rising as more downstream consumers read the model
directly:

```plot
{"title": "Rework cost vs MBD/semantic-PMI adoption maturity", "xLabel": "MBD adoption maturity", "yLabel": "relative rework cost", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "rework cost decay", "color": "#16a34a"}]}
```

**Next:** automating CAD and letting algorithms generate optimal geometry.
