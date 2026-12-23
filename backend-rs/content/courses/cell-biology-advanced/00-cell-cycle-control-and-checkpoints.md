
# Cell-cycle control and checkpoints

The **cell cycle** (G1 -> S -> G2 -> M) is driven by oscillating
**cyclin–CDK** complexes. Cyclin levels rise and fall while CDK is constitutive;
their product times each transition. Activity is sharpened by phosphorylation
(Wee1 inhibits, Cdc25 activates) and by CDK inhibitors (p21, p27).

```mermaid
flowchart LR
  G1["G1"] -->|G1/S CDK| S["S (DNA replication)"]
  S --> G2["G2"]
  G2 -->|M-CDK| M["M (mitosis)"]
  M --> G1
  RP["Restriction point (Rb/E2F)"] --> S
```

**Checkpoints** halt progression until conditions are met: the **G1/S
restriction point** (growth signals, Rb–E2F), the **G2/M DNA-damage** checkpoint
(ATM/ATR -> Chk -> p53), and the **spindle assembly checkpoint** (kinetochore
attachment, the APC/C inhibited until all chromosomes are bioriented).

Cyclin–CDK activation is **switch-like** (bistable), a steep sigmoid in mitotic
trigger versus cyclin level, giving an all-or-none commitment:

```plot
{"title": "Switch-like M-CDK activation vs cyclin level", "xLabel": "cyclin level (relative)", "yLabel": "active CDK fraction", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^4)", "label": "ultrasensitive switch", "color": "#2563eb"}]}
```

**Next:** how cells decide to die.
