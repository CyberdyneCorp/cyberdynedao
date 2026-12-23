
# Molecular basis of metabolic disease

When regulation breaks, disease follows. In **type 2 diabetes**, tissues become
**insulin-resistant**: the same insulin produces a diminished glucose-uptake
response, so the pancreas compensates with more insulin until β-cells fail and
hyperglycaemia results. Chronic high glucose drives non-enzymatic glycation of
proteins (measured as **HbA1c**) and vascular damage.

```mermaid
flowchart LR
  IR["Insulin resistance"] --> COMP["β-cell hypersecretion compensates"]
  COMP --> FAIL["β-cell exhaustion"]
  FAIL --> HG["Hyperglycaemia → glycation, complications"]
```

Insulin resistance blunts the dose–response: the curve shifts right and its
maximum drops, so much higher insulin is needed for the same effect. Compare a
normal response with a resistant one:

```plot
{"title": "Insulin dose–response: normal vs resistant", "xLabel": "insulin (log dose, shifted)", "yLabel": "glucose uptake (fraction max)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "normal", "color": "#2563eb"}, {"expr": "0.6/(1+exp(-(x-6)))", "label": "insulin resistant", "color": "#dc2626"}]}
```

Many diseases are **inborn errors of metabolism** — single-enzyme defects.
Phenylketonuria (loss of phenylalanine hydroxylase) lets phenylalanine
accumulate to neurotoxic levels; Tay–Sachs, Gaucher and the glycogen-storage
diseases follow the same logic of a blocked step backing up substrate.
**Mitochondrial disorders** impair oxidative phosphorylation and strike
energy-hungry tissues hardest. Understanding the broken step pinpoints both
diagnosis and therapy (e.g. dietary phenylalanine restriction in PKU).

**Next:** the computational and AI methods reshaping biochemistry.
