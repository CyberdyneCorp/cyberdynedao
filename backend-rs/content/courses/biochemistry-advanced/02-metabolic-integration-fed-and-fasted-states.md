
# Metabolic integration: fed and fasted states

Whole-body metabolism is orchestrated by hormones that switch tissues between
storing and mobilising fuel. After a meal, rising glucose triggers **insulin**
from pancreatic β-cells: it promotes glucose uptake (GLUT4), glycogen synthesis,
lipogenesis and protein synthesis — the **anabolic, fed state**. During fasting,
falling glucose triggers **glucagon** (and adrenaline in stress): glycogen is
broken down (**glycogenolysis**), then glucose is synthesised de novo
(**gluconeogenesis**), and fat is mobilised (**lipolysis**).

```mermaid
flowchart LR
  FED["Fed state (insulin)"] --> STORE["Glycogen + fat synthesis, glucose uptake"]
  FAST["Fasted state (glucagon)"] --> MOB["Glycogenolysis → gluconeogenesis → lipolysis"]
  MOB --> KET["Prolonged fast: ketone bodies fuel brain"]
```

Tissues specialise. Liver buffers blood glucose and is the gluconeogenic and
ketogenic hub; muscle hoards glycogen for its own use; adipose stores
triacylglycerol; the brain normally burns glucose but adapts to **ketone
bodies** during prolonged starvation, sparing muscle protein. Fatty-acid
**β-oxidation** feeds acetyl-CoA into the TCA cycle and yields far more ATP per
carbon than carbohydrate.

As fasting continues, hepatic glycogen depletes within ~24 h and the body
transitions to fat-derived fuels; plasma ketones rise roughly exponentially over
days:

```plot
{"title": "Plasma ketone bodies during fasting", "xLabel": "days of fasting", "yLabel": "ketone concentration (mM)", "xRange": [0, 10], "yRange": [0, 8], "grid": true, "functions": [{"expr": "0.5*exp(0.28*x)", "label": "rising ketogenesis", "color": "#dc2626"}]}
```

**Next:** the regulatory logic — allostery, covalent modification and cascades.
