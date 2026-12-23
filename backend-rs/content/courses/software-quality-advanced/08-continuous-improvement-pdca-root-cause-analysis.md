# Continuous improvement: PDCA & root-cause analysis

The top of every maturity model (CMMI level 5, MPS.BR level 5) is **continuous
improvement** — and its engine is the **PDCA cycle** (Plan-Do-Check-Act, the
Deming cycle):

- **Plan** — identify a problem or opportunity and plan a change/experiment.
- **Do** — implement the change on a small scale.
- **Check** — measure the results against the expected outcome.
- **Act** — if it worked, **standardise** it; if not, adjust and loop again.

```mermaid
stateDiagram-v2
  [*] --> Plan
  Plan --> Do
  Do --> Check
  Check --> Act
  Act --> Plan: iterate / standardise
```

PDCA never "finishes" — it spins continuously, each turn raising the baseline.

**Root-cause analysis (RCA)** is what feeds the *Plan* step with real problems.
Instead of patching symptoms, you trace a defect or incident to its underlying
cause. Two common tools:

- **5 Whys** — ask "why?" repeatedly until you reach a process cause, not a
  surface one.
- **Fishbone / Ishikawa diagram** — categorise candidate causes (people, process,
  tools, environment, materials) to structure the hunt.

This is exactly the spirit of **MPS.BR level 5's "causal analysis and
resolution"** and CMMI level 5: don't just fix the bug — fix the *process* that
let the bug in, so the whole class of defects stops recurring. Over many PDCA
turns guided by RCA, the escaped-defect rate falls and the organisation's
maturity genuinely rises — improvement compounds:

```plot
{"title": "Escaped defects fall as PDCA cycles compound", "xLabel": "improvement cycles", "yLabel": "escaped defects per release", "xRange": [0, 12], "yRange": [0, 55], "functions": [{"expr": "50 * exp(-0.3 * x)", "label": "escaped defects", "color": "#2563eb"}]}
```
