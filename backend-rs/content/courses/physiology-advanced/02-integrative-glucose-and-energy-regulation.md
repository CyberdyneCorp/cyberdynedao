
# Integrative glucose and energy regulation

Plasma glucose is held near 5 mmol/L by opposing hormones. After a meal,
**β-cells** sense glucose (via GLUT2 and glucokinase → ATP → K_ATP channel
closure → Ca²⁺ entry) and secrete **insulin**, which binds an RTK to promote
glucose uptake (GLUT4) and storage. In fasting, **glucagon**, cortisol and
adrenaline raise glucose by glycogenolysis and gluconeogenesis.

Glucose-stimulated insulin secretion is **sigmoidal** and shows
**cooperativity**, well described by a **Hill function**:

$$\theta=\frac{[G]^n}{K^n+[G]^n}$$

with Hill coefficient $n>1$. This sharpens the threshold so insulin rises
steeply once glucose exceeds ~5 mmol/L. **Type 2 diabetes** is loss of insulin
sensitivity plus β-cell failure — a shifted, flattened response that integrates
liver, muscle, fat and brain signals (leptin, incretins).

```mermaid
flowchart LR
  Meal[Glucose rises] --> B[Beta cell senses glucose]
  B --> Ins[Insulin secretion]
  Ins --> U[GLUT4 uptake + glycogen storage]
  U --> G[Glucose falls]
  G -->|negative feedback| B
```

```plot
{"title": "Glucose-stimulated insulin secretion (Hill, cooperative)", "xLabel": "glucose [G]", "yLabel": "fractional insulin response", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill, n=2", "color": "#dc2626"}]}
```

**Next:** the immune system as a regulated response.
