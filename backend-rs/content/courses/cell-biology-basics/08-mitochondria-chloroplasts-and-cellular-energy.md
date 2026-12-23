
# Mitochondria, chloroplasts and cellular energy

Cells run on **ATP**, the universal energy currency. The **mitochondrion**
generates most of it through aerobic respiration; in plants and algae the
**chloroplast** captures light to fix carbon. Both are double-membraned and,
under the **endosymbiotic theory**, descend from engulfed bacteria — they keep
their own circular DNA and 70S-type ribosomes.

```mermaid
flowchart LR
  GLU["Glucose"] -->|glycolysis (cytosol)| PYR["Pyruvate + 2 ATP"]
  PYR -->|matrix| KREBS["Krebs cycle: NADH, FADH2"]
  KREBS --> ETC["Electron transport chain"]
  ETC -->|proton gradient| ATP["ATP synthase -> ~30 ATP"]
```

The engine is **chemiosmosis** (Mitchell's hypothesis): the electron transport
chain pumps protons across the inner membrane, building a **proton-motive force**;
protons flow back through **ATP synthase**, whose rotation phosphorylates ADP.
Folded **cristae** maximise inner-membrane area for this machinery.

Respiration rate saturates with oxygen availability much like an enzyme with its
substrate — fast at first, then plateauing as the chain runs at capacity, a
Michaelis–Menten-shaped curve:

```plot
{"title": "Respiration rate vs oxygen availability", "xLabel": "[O2] (relative)", "yLabel": "O2 consumption rate", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating respiration", "color": "#dc2626"}]}
```

Photosynthesis runs the reverse balance: light reactions in the thylakoid build
ATP and NADPH, the Calvin cycle in the stroma fixes CO2 into sugar.

**Next:** test your understanding of the cell's foundations.
