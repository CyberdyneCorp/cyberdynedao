
# 3D-QSAR: CoMFA and CoMSIA

**3D-QSAR** correlates activity with the three-dimensional fields a molecule
projects, rather than scalar descriptors. **Comparative Molecular Field Analysis
(CoMFA)**, introduced by Cramer in 1988, aligns a series of molecules in a common
frame, places them in a 3D grid, and at each grid point computes **steric**
(Lennard-Jones) and **electrostatic** (Coulombic) interaction energies with a
probe atom. The thousands of grid energies become descriptors, and **PLS**
regresses them against activity.

**CoMSIA** (Comparative Molecular Similarity Indices Analysis) replaces the
steep Lennard-Jones potential with smooth **Gaussian similarity** functions and
adds hydrophobic and hydrogen-bond donor/acceptor fields, avoiding CoMFA's
singularities near atoms. The Gaussian form keeps field values finite and
differentiable everywhere:

```plot
{"title": "CoMSIA Gaussian field vs CoMFA steric singularity", "xLabel": "distance from atom (A)", "yLabel": "field value", "xRange": [0.5, 6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.5*(x-2)^2)", "label": "CoMSIA Gaussian", "color": "#2563eb"}]}
```

Results are displayed as **contour maps** showing where bulk or charge favours or
disfavours activity. The Achilles' heel of 3D-QSAR is **alignment**: poorly
aligned molecules give meaningless fields, so success hinges on a good bioactive
conformation and superposition.

```mermaid
flowchart LR
  SER["Aligned molecule series"] --> GRID["3D grid + probe"]
  GRID --> FIELDS["Steric / electrostatic / HB fields"]
  FIELDS --> PLS["PLS regression"]
  PLS --> CONT["Contour maps + prediction"]
```

**Next:** abstracting the binding requirements into a pharmacophore.
