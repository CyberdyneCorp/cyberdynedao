
# Work and the work-energy theorem

Work is force integrated over displacement, $U=\int \mathbf F\cdot d\mathbf r$. Only the force component along the path does work; a force perpendicular to motion (like the normal force) does none. The **work-energy theorem** states that the net work equals the change in kinetic energy:
$$U_{1\to2}=\Delta T = \tfrac12 m v_2^2 - \tfrac12 m v_1^2.$$
This is a scalar equation — no need to track direction — which makes it the fastest route to a *speed* when forces vary with position.

A spring stores work $\tfrac12 k x^2$; gravity does work $-mg\,\Delta h$; constant friction removes $\mu_k N\,d$. Example: a $2\,$kg block slides $3\,$m down a $30^\circ$ incline ($\mu_k=0.2$) from rest. Net work $=mg\sin30^\circ\cdot3-\mu_k mg\cos30^\circ\cdot3\approx 29.4-10.2=19.2\,$J, so $v=\sqrt{2\cdot19.2/2}\approx 4.4\,$m/s.

```plot
{"title": "Kinetic energy vs distance down incline", "xLabel": "distance (m)", "yLabel": "T (J)", "xRange": [0,3], "yRange": [0,20], "grid": true, "functions": [{"expr": "6.4*x", "label": "T = (net work/length) * d", "color": "#16a34a"}]}
```

```python
import numpy as np
m, g, mu, th, d = 2.0, 9.81, 0.2, np.deg2rad(30), 3.0
U = m*g*np.sin(th)*d - mu*m*g*np.cos(th)*d
v = np.sqrt(2*U/m)
print(f"net work {U:.1f} J, v {v:.2f} m/s")
```

**Next:** when energy is conserved.
