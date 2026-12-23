
# From cells to systems

The body is built in a **hierarchy**: molecules form **cells**, similar cells
form **tissues**, tissues form **organs**, organs cooperate as **organ
systems**, and the systems together make the **organism**. There are four basic
tissue types — **epithelial** (covering and secreting), **connective**
(supporting, including blood and bone), **muscle** (contracting), and **nervous**
(signalling).

The organ systems are functionally interdependent. The **respiratory** and
**cardiovascular** systems jointly deliver O₂ and remove CO₂; the **renal**
system tunes fluid, electrolytes and $pH$; the **nervous** and **endocrine**
systems are the two great control systems — fast/electrical and
slow/chemical respectively. Homeostasis is the emergent property of these loops
working together.

```mermaid
flowchart LR
  M[Molecules] --> C[Cells]
  C --> T[Tissues]
  T --> O[Organs]
  O --> S[Organ systems]
  S --> B[Organism]
```

```plot
{"title": "Metabolic rate vs body mass (allometry)", "xLabel": "body mass (relative)", "yLabel": "metabolic rate (relative)", "xRange": [0.1,10], "yRange": [0,6], "grid": true, "functions": [{"expr": "x^0.75", "label": "Kleiber: rate ~ mass^0.75", "color": "#2563eb"}]}
```

**Next:** test your grasp of the foundations.
