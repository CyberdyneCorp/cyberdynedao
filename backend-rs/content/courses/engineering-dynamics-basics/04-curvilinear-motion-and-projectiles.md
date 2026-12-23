
# Curvilinear motion and projectiles

In two dimensions, position is a vector $\mathbf r(t)=x\,\hat\imath+y\,\hat\jmath$, with $\mathbf v=\dot{\mathbf r}$ and $\mathbf a=\dot{\mathbf v}$. The components decouple when the acceleration is constant — exactly the **projectile** case, where gravity acts only downward:
$$x=v_0\cos\theta\,t,\qquad y=v_0\sin\theta\,t-\tfrac12 g t^2.$$
Eliminating $t$ gives the parabolic trajectory. Range on flat ground is $R=\frac{v_0^2\sin 2\theta}{g}$, maximized at $\theta=45^\circ$; maximum height is $H=\frac{v_0^2\sin^2\theta}{2g}$.

The horizontal velocity is constant (no horizontal force); only the vertical component changes. That single insight solves most projectile problems.

```plot
{"title": "Projectile path (v0=20 m/s, 45 deg)", "xLabel": "x (m)", "yLabel": "y (m)", "xRange": [0,42], "yRange": [0,12], "grid": true, "functions": [{"expr": "x - 9.81/(2*(20*0.7071)^2)*x^2", "label": "y(x)", "color": "#16a34a"}]}
```

```python
import numpy as np
v0, th, g = 20.0, np.deg2rad(45), 9.81
R = v0**2*np.sin(2*th)/g
H = (v0*np.sin(th))**2/(2*g)
print(f"range {R:.1f} m, apex {H:.1f} m")
```

**Next:** the natural axes of a curved path.
