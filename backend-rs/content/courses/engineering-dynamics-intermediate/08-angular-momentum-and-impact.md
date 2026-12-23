
# Angular momentum and impact

The **angular momentum** of a particle about a point O is $\mathbf H_O=\mathbf r\times m\mathbf v$, and the moment of the net force changes it: $\sum\mathbf M_O=\dot{\mathbf H}_O$. With no external moment about O, $H_O$ is conserved — why a skater spins faster pulling arms in, and why central-force orbits sweep equal areas in equal times.

**Impact** combines momentum conservation with the **coefficient of restitution** $e$, the ratio of separation to approach speed along the line of impact:
$$e=\frac{v_{B}'-v_{A}'}{v_A-v_B},\qquad 0\le e\le 1.$$
$e=1$ is perfectly elastic (kinetic energy conserved); $e=0$ is perfectly plastic (bodies stick). Together $m_A v_A+m_B v_B = m_A v_A'+m_B v_B'$ and the $e$ relation solve for both post-impact speeds.

```python
import numpy as np
mA, mB, vA, vB, e = 2.0, 3.0, 6.0, -1.0, 0.7
# solve [mA mB; -1 1] [vA'; vB'] = [mA vA + mB vB; e(vA - vB)]
A = np.array([[mA, mB], [-1, 1]])
b = np.array([mA*vA + mB*vB, e*(vA - vB)])
vAp, vBp = np.linalg.solve(A, b)
print(f"vA'={vAp:.2f}, vB'={vBp:.2f} m/s")
```

```plot
{"title": "Energy retained in central impact vs e", "xLabel": "restitution e", "yLabel": "fraction KE kept", "xRange": [0,1], "yRange": [0,1], "grid": true, "functions": [{"expr": "0.4 + 0.6*x^2", "label": "schematic KE fraction", "color": "#16a34a"}]}
```

**Next:** integrating the equations of motion numerically.
