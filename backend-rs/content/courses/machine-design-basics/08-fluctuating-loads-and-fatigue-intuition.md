
# Fluctuating loads and fatigue intuition

Most machine elements fail not from one big overload but from **fatigue** —
damage accumulated under many cycles of load far below the static strength. A
rotating shaft, a vibrating bracket, a gear tooth: each sees a stress that
**fluctuates** in time. We describe it by its **mean** and **amplitude**:

$$\sigma_m = \frac{\sigma_{\max}+\sigma_{\min}}{2}, \qquad
\sigma_a = \frac{\sigma_{\max}-\sigma_{\min}}{2}.$$

Plot stress amplitude against the number of cycles to failure $N_f$ on log axes
and you get the **S-N (Wöhler) curve**. Steels show an **endurance limit**
$S_e$ (around half the ultimate strength) below which life is effectively
infinite; aluminium has no true limit and keeps declining:

```plot
{"title": "S-N curve: stress amplitude vs log cycles", "xLabel": "log10(cycles to failure)", "yLabel": "stress amplitude (MPa)", "xRange": [3, 8], "yRange": [100, 500], "grid": true, "functions": [{"expr": "650 - 70*x", "label": "finite-life region", "color": "#dc2626"}, {"expr": "200", "label": "endurance limit Se", "color": "#16a34a"}]}
```

The practical message: design against the *amplitude* of the fluctuating stress,
keep it below $S_e$ for infinite life, and treat notches, surface finish and size
as life-killers. Fatigue is the leading cause of in-service mechanical failure.

```mermaid
flowchart LR
  F["Fluctuating load"] --> M["Mean stress sigma_m"]
  F --> A["Amplitude sigma_a"]
  A --> SN["Compare to S-N / endurance limit Se"]
  SN --> LIFE["Predict life Nf"]
```

**Next:** the toolbox of machine elements you will design.
