
# Rigid-body kinetics and rolling

Planar rigid-body motion obeys three scalar equations: two for translation of the mass center G and one for rotation,
$$\sum F_x=m a_{Gx},\quad \sum F_y=m a_{Gy},\quad \sum M_G=I_G\,\alpha.$$
For **rolling without slipping**, the contact point is the instantaneous center, giving the kinematic constraint $a_G=R\alpha$ and requiring the friction force to satisfy $f\le\mu_s N$ (exceed it and the body slips).

Classic result: a cylinder rolling down a $\theta$ incline has $a_G=\frac{g\sin\theta}{1+I_G/(mR^2)}$. A solid cylinder ($I_G=\tfrac12 mR^2$) gives $a_G=\tfrac23 g\sin\theta$; a hoop ($I_G=mR^2$) only $\tfrac12 g\sin\theta$ — more rotational inertia, slower descent, independent of mass and radius.

```python
import numpy as np
g, th = 9.81, np.deg2rad(20)
for name, c in [("solid cyl", 0.5), ("hoop", 1.0), ("sphere", 0.4)]:
    a = g*np.sin(th)/(1 + c)
    print(f"{name:9s}: a_G = {a:.2f} m/s^2")
```

```plot
{"title": "Roll-down acceleration vs inertia factor I/(mR^2)", "xLabel": "I/(mR^2)", "yLabel": "a_G (m/s^2)", "xRange": [0,1.2], "yRange": [0,4], "grid": true, "functions": [{"expr": "9.81*0.342/(1+x)", "label": "a_G = g sin(theta)/(1+c)", "color": "#dc2626"}]}
```

**Next:** energy and momentum for rigid bodies.
