
# Glycolysis and the citric acid cycle

**Glycolysis** is the universal, oxygen-independent pathway that splits one
glucose into two pyruvate through ten cytosolic steps. An initial **investment
phase** spends 2 ATP to phosphorylate and cleave glucose; the **payoff phase**
then harvests 4 ATP (by substrate-level phosphorylation) and 2 NADH, for a net
gain of **2 ATP and 2 NADH** per glucose. The committed, rate-limiting step is
phosphofructokinase-1, the pathway's key regulatory valve.

Under aerobic conditions pyruvate enters mitochondria, is oxidatively
decarboxylated by **pyruvate dehydrogenase** to acetyl-CoA, and feeds the
**citric acid cycle** (Krebs / TCA cycle). Each acetyl-CoA turn releases 2 CO₂
and stores energy as **3 NADH, 1 FADH₂ and 1 GTP**, regenerating oxaloacetate to
continue.

```mermaid
flowchart LR
  GLU["Glucose"] -->|"glycolysis"| PYR["2 Pyruvate (+2 ATP, +2 NADH)"]
  PYR -->|"PDH"| ACA["Acetyl-CoA + CO2 + NADH"]
  ACA -->|"citric acid cycle"| RED["per turn: 3 NADH, FADH2, GTP, 2 CO2"]
  RED --> ETC["Electron transport chain"]
```

The cycle is amphibolic: its intermediates also feed biosynthesis of amino
acids, haem and other building blocks, so they must be replenished by
**anaplerotic** reactions. The reducing equivalents (NADH, FADH₂) are the real
prize — their energy is cashed in next. The cumulative ATP yield rises with the
glucose processed:

```plot
{"title": "Cumulative ATP yield from glucose (aerobic)", "xLabel": "glucose molecules", "yLabel": "ATP equivalents", "xRange": [0, 10], "yRange": [0, 320], "grid": true, "functions": [{"expr": "30*x", "label": "≈ 30–32 ATP per glucose", "color": "#2563eb"}]}
```

**Next:** test your grasp of structure, kinetics and energetics.
