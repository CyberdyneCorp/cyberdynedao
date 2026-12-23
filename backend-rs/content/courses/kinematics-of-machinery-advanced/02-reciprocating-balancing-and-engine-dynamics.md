
# Reciprocating balancing and engine dynamics

A slider-crank's piston acceleration is not a pure sinusoid. Expanding the exact
kinematics for crank radius $r$, rod length $l$ and ratio $n = l/r$ gives the
piston acceleration

$$a_p \approx r\omega^2\left(\cos\theta + \frac{\cos 2\theta}{n}\right)$$

The $\cos\theta$ term is the **primary** inertia force (frequency $\omega$); the
$\cos 2\theta$ term is the **secondary** (frequency $2\omega$). Primary forces can
be balanced by counterweights or balance shafts running at $\omega$; secondary
forces need shafts at $2\omega$ (e.g. Lanchester balancers in inline-four
engines).

```python
import numpy as np
r, l, w = 0.04, 0.14, 300.0        # m, m, rad/s
n = l/r
th = np.linspace(0, 2*np.pi, 400)
a = r*w**2*(np.cos(th) + np.cos(2*th)/n)        # piston acceleration
primary   = r*w**2*np.cos(th)
secondary = r*w**2*np.cos(2*th)/n
```

Engine **configuration** determines which orders cancel: an inline-six is
naturally balanced in primary and secondary forces and couples; a 90-deg V8 with
a cross-plane crank balances primaries with counterweights. The acceleration
shows the characteristic asymmetry from the secondary term:

```plot
{"title": "Piston acceleration: primary + secondary", "xLabel": "crank angle (rad)", "yLabel": "acceleration (norm.)", "xRange": [0, 6.28], "yRange": [-1.6, 1.6], "grid": true, "functions": [{"expr": "cos(x)+0.28*cos(2*x)", "label": "a_p (n = 3.5)", "color": "#2563eb"}, {"expr": "cos(x)", "label": "primary only", "color": "#dc2626"}]}
```

**Next:** the inverse problem - synthesizing a mechanism for a task.
