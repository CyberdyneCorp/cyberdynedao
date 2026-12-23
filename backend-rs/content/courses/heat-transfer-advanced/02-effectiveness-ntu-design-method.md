
# Effectiveness-NTU design method

LMTD needs the outlet temperatures; for a *rating* problem (given $UA$ and inlet
conditions, find performance) the **effectiveness-NTU** method is cleaner.
Define the heat-capacity rates $C = \dot m c_p$, with $C_{min}, C_{max}$ the
smaller and larger. Then

$$\text{NTU} = \frac{UA}{C_{min}}, \qquad C_r = \frac{C_{min}}{C_{max}},
\qquad \varepsilon = \frac{q}{q_{max}}, \qquad q_{max} = C_{min}(T_{h,i}-T_{c,i}).$$

Each configuration has an $\varepsilon = f(\text{NTU}, C_r)$ relation. For
counterflow,

$$\varepsilon = \frac{1 - e^{-\text{NTU}(1-C_r)}}{1 - C_r\,e^{-\text{NTU}(1-C_r)}}.$$

Effectiveness rises with NTU but with diminishing returns — past NTU ≈ 3–4,
adding area buys little. This curve drives the size/cost trade-off.

```plot
{"title": "Effectiveness vs NTU (counterflow, Cr=0.5) - diminishing returns", "xLabel": "NTU", "yLabel": "effectiveness", "xRange": [0, 6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "(1-exp(-x*0.5))/(1-0.5*exp(-x*0.5))", "label": "epsilon (Cr=0.5)", "color": "#2563eb"}]}
```

```python
import numpy as np

def eps_counterflow(NTU, Cr):
    if abs(Cr - 1.0) < 1e-9:
        return NTU / (1 + NTU)
    e = np.exp(-NTU * (1 - Cr))
    return (1 - e) / (1 - Cr * e)

UA, Cmin, Cmax = 2000.0, 1500.0, 3000.0
NTU, Cr = UA / Cmin, Cmin / Cmax
eps = eps_counterflow(NTU, Cr)
qmax = Cmin * (120.0 - 20.0)
print(f"NTU={NTU:.2f} eps={eps:.3f} q={eps*qmax/1000:.1f} kW")
```

**Next:** the high-h regimes — boiling and condensation.
