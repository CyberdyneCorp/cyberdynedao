
# Verification of the final printed part

The capstone closes by proving the *physical* part meets the brief — simulation is
necessary but not sufficient. Verification spans dimensions, internal integrity
and mechanical performance.

```mermaid
flowchart TB
  PRINT["Printed part"] --> POST["Heat-treat / HIP / machine seats"]
  POST --> DIM["Dimensional: CMM / 3D scan vs CAD"]
  DIM --> NDT["NDT: CT scan for porosity / inclusions"]
  NDT --> TEST["Mechanical test: load to spec"]
  TEST --> COMP["Compare to FEA + requirements"]
  COMP -->|gap| ROOT["Root-cause: process, model, or design"]
  COMP -->|pass| SIGN["Sign off"]
```

What to check, and why:

- **Dimensional** — CT or structured-light scan overlaid on CAD catches shrinkage
  and distortion; bolt holes and bearing seats are usually post-machined to
  tolerance.
- **Internal quality** — **CT porosity** analysis matters because lack-of-fusion
  voids slash fatigue life; correlate with process parameters.
- **Mechanical** — a static proof load and, for cyclic duty, fatigue testing.
  Compare measured stiffness/strength to FEA to **validate the model**, not just
  the part.

Fatigue deserves attention: as-built surfaces are rough, so the S-N curve sits
below wrought data unless surfaces are finished or HIP'd.

```plot
{"title": "S-N: as-built vs finished additive metal", "xLabel": "log10 cycles to failure", "yLabel": "stress amplitude (MPa)", "xRange": [3, 7], "yRange": [80, 320], "grid": true, "functions": [{"expr": "400-45*x", "label": "machined / HIP", "color": "#16a34a"}, {"expr": "320-45*x", "label": "as-built (rough)", "color": "#dc2626"}]}
```

Discrepancies feed the loop: a stiffness gap may mean wrong material data, a
porosity finding may mean re-tuning the process. Only after a clean pass do you
sign the part off against the original requirements.

**Next:** check the advanced material.
