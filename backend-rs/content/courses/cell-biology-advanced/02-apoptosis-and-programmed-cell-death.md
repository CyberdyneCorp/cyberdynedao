
# Apoptosis and programmed cell death

**Apoptosis** is regulated, non-inflammatory cell death essential for
development and homeostasis. It is executed by **caspases** — cysteine proteases
acting in a cascade of initiators (caspase-8, -9) and executioners (caspase-3,
-7).

```mermaid
flowchart TB
  DEATH["Apoptotic triggers"] --> EXT["Extrinsic: death receptors (Fas/TNF)"]
  DEATH --> INT["Intrinsic: mitochondrial"]
  EXT --> C8["Caspase-8"]
  INT --> CYTC["Bax/Bak -> cytochrome c -> apoptosome -> Caspase-9"]
  C8 --> EXEC["Executioner caspase-3"]
  CYTC --> EXEC
  EXEC --> APOP["DNA fragmentation, blebbing, phagocytosis"]
```

The **intrinsic pathway** is gated at the mitochondrion by the **Bcl-2 family**:
pro-apoptotic Bax/Bak permeabilise the outer membrane (MOMP) releasing
cytochrome c; anti-apoptotic Bcl-2/Bcl-xL restrain them. The balance is a
rheostat — but downstream of MOMP, caspase activation is an irreversible,
self-amplifying switch (the "point of no return"):

```plot
{"title": "Caspase activation after MOMP (cumulative)", "xLabel": "time after MOMP (relative)", "yLabel": "active caspase-3", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-4)))", "label": "irreversible activation", "color": "#dc2626"}]}
```

Distinct from apoptosis are **necroptosis** (RIPK/MLKL, lytic) and **pyroptosis**
(gasdermin pores, inflammatory) — therapeutically relevant in cancer and
infection.

**Next:** what happens when these controls fail.
