
# Matched molecular pairs

A **matched molecular pair (MMP)** is two molecules that differ by a single,
well-defined structural transformation — for example, replacing an H by a methyl,
or an ester by an amide — while the rest of the molecule (the *context*) stays
fixed. By comparing the property values of many such pairs sharing the *same*
transformation, we can attribute the average property change to that one edit.

MMP analysis is the data-mining engine behind much modern SAR. Pool every
H→Cl pair in a dataset and the distribution of $\Delta pIC_{50}$ tells you, on
average, what a chlorine does to potency in that series. It separates the *signal*
of a transformation from molecule-to-molecule noise, and it surfaces activity
cliffs automatically (transformations with a wide, bimodal $\Delta$ distribution).

```plot
{"title": "Distribution of activity change for one transformation", "xLabel": "delta pIC50 bin", "yLabel": "relative frequency", "xRange": [-4, 4], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-(x-1)^2)", "label": "H to Cl pairs", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  DB["Compound dataset"] --> FRAG["Fragment / index molecules"]
  FRAG --> PAIR["Find pairs differing by one edit"]
  PAIR --> DELTA["Aggregate delta-property per transformation"]
  DELTA --> RULE["SAR transformation rules"]
```

**Next:** assembling descriptors and activity into your first linear QSAR model.
