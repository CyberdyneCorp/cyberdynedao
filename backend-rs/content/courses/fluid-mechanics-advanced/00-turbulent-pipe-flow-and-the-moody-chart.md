
# Turbulent pipe flow and the Moody chart

In turbulent pipe flow the **Darcy friction factor** $f$ depends on Reynolds
number and **relative roughness** $\varepsilon/D$. The implicit
**Colebrook-White** equation is the standard:

$$\frac{1}{\sqrt{f}} = -2\log_{10}\!\left(\frac{\varepsilon/D}{3.7} + \frac{2.51}{\mathrm{Re}\sqrt{f}}\right).$$

The **Moody chart** plots its solution. Two limits matter: the **smooth-pipe**
curve at low roughness, and the **fully rough** regime at high $\mathrm{Re}$
where $f$ becomes constant (viscosity stops mattering). For a quick explicit
estimate, the **Haaland** equation is within ~2 %.

```plot
{"title": "Friction factor: laminar vs turbulent (smooth) regimes", "xLabel": "log10(Re)", "yLabel": "friction factor f", "xRange": [3, 7], "yRange": [0, 0.05], "grid": true, "functions": [{"expr": "0.316/exp(0.25*log(10)*x)", "label": "Blasius f = 0.316 Re^-0.25", "color": "#2563eb"}]}
```

Solve Colebrook by fixed-point iteration:

```python
import numpy as np

def colebrook(Re, eps_D, f=0.02):
    for _ in range(50):
        rhs = -2*np.log10(eps_D/3.7 + 2.51/(Re*np.sqrt(f)))
        f = 1.0/rhs**2
    return f

f = colebrook(1e5, 1e-3)
print(f"f = {f:.4f}")          # head loss via Darcy-Weisbach next
```

**Next:** the thin viscous region near walls — boundary layers.
