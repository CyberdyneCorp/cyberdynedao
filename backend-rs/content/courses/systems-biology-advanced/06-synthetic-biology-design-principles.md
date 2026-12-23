
# Synthetic biology design principles

**Synthetic biology** uses systems-biology models to *engineer* new cellular
behaviour from standardised parts (promoters, ribosome-binding sites, coding
sequences, terminators). Foundational devices include the **toggle switch**
(Gardner et al. 2000), two mutually repressing genes giving stable memory, and
the **repressilator** (Elowitz & Leibler 2000), a three-gene ring that
oscillates.

The engineering ethos is **abstraction** (parts → devices → systems),
**characterisation** in standard units, and **orthogonality** so parts do not
interfere. Real designs must respect **load and resource competition** (shared
ribosomes/RNA polymerase couple circuits) and **noise**. Model-guided design,
increasingly assisted by ML for sequence-to-function prediction, shortens the
**design–build–test–learn** cycle.

```mermaid
flowchart LR
  DESIGN["Design (model)"] --> BUILD["Build (assemble DNA)"]
  BUILD --> TEST["Test (measure)"]
  TEST --> LEARN["Learn (fit / refine)"]
  LEARN --> DESIGN
```

A repressor-based switch shows the steep, near-digital input–output transfer
function engineers exploit for reliable ON/OFF logic:

```plot
{"title": "Engineered switch transfer function (sharp threshold)", "xLabel": "input (repressor)", "yLabel": "output expression", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(x/5)^4)", "label": "repression transfer", "color": "#2563eb"}]}
```

**Next:** behaviour that emerges across whole populations.
