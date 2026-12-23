
# Conservation of mass and the continuity equation

The **Reynolds transport theorem (RTT)** converts a system law (mass, momentum,
energy follow the matter) into a **control-volume** statement we can apply to a
fixed region. For any extensive property $B$ with intensive value $b$,

$$\frac{dB_{sys}}{dt} = \frac{\partial}{\partial t}\!\int_{CV}\! \rho b\,dV + \int_{CS}\! \rho b\,(\mathbf{u}\cdot\mathbf{n})\,dA.$$

Setting $B=$ mass ($b=1$) and $dB_{sys}/dt=0$ gives **continuity**: storage plus
net outflow is zero. For **steady, incompressible** flow through a duct with one
inlet and one outlet this reduces to

$$Q = A_1 V_1 = A_2 V_2 = \text{const}.$$

So the velocity rises where the area shrinks — the hyperbola below.

```plot
{"title": "Continuity: velocity vs area at fixed Q = 0.5 m^3/s", "xLabel": "area A (m^2)", "yLabel": "velocity V (m/s)", "xRange": [0.05, 1], "yRange": [0, 12], "grid": true, "functions": [{"expr": "0.5/x", "label": "V = Q / A", "color": "#2563eb"}]}
```

The differential form for compressible flow is

$$\frac{\partial \rho}{\partial t} + \nabla\cdot(\rho\mathbf{u}) = 0.$$

```python
import numpy as np

Q = 0.5                       # m^3/s, fixed volumetric flow
A = np.array([0.5, 0.2, 0.1]) # duct areas, m^2
V = Q / A                     # continuity gives velocity
print("V (m/s):", np.round(V, 2))  # [1.   2.5  5. ]
```

**Next:** Bernoulli's equation — energy along a streamline.
