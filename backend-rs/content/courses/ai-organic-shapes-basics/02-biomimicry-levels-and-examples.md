
# Biomimicry: levels and examples

**Biomimicry** is design inspired by biological strategies. It works at three
levels: copying **form** (shape), **process** (how it is made/works), or **system**
(how parts cooperate). Higher levels transfer more deeply but are harder to
abstract.

```mermaid
flowchart TB
  BIO["Biological model"] --> FORM["Form: shark-skin riblets, gecko adhesion"]
  BIO --> PROC["Process: self-healing, growth, folding"]
  BIO --> SYS["System: termite-mound ventilation, ecosystems"]
  FORM --> ENG["Engineered solution"]
  PROC --> ENG
  SYS --> ENG
```

Classic cases: **shark-skin riblets** reduce turbulent drag; **lotus-leaf**
micro-bumps make surfaces self-cleaning; **honeycomb** cores give panels high
bending stiffness per weight; **bone trabeculae** align with principal stresses
(Wolff's law). The honeycomb is a good number: hexagonal cells maximise enclosed
area per unit wall length, so bending stiffness per mass beats a solid plate as
the panel gets thicker (stiffness scales with thickness cubed, mass only linearly):

```plot
{"title": "Sandwich-panel bending stiffness vs core thickness", "xLabel": "core thickness t (mm)", "yLabel": "relative bending stiffness", "xRange": [1, 20], "yRange": [0, 90], "grid": true, "functions": [{"expr": "0.01*x^3", "label": "stiffness ~ t^3 (mass ~ t)", "color": "#2563eb"}]}
```

The discipline: **abstract** the principle (drag-reducing grooves), don't just
copy the animal. That abstraction is where engineering judgement lives.

**Next:** scaling laws — why size changes everything.
