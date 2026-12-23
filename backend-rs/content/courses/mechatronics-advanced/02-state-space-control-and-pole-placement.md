
# State-space control and pole placement

PID handles single loops, but multivariable, coupled systems (a balancing robot, a quadrotor) call for **state-space** design. A linear plant is
$$\dot x = Ax + Bu,\qquad y = Cx.$$
If the pair $(A,B)$ is **controllable** (the controllability matrix $\mathcal C=[B\;AB\;\dots\;A^{n-1}B]$ has full rank), we can place the closed-loop poles anywhere with **full-state feedback** $u=-Kx$, giving $\dot x=(A-BK)x$. Choosing $K$ to set the eigenvalues of $A-BK$ is **pole placement**; choosing it to minimise $\int (x^\top Qx+u^\top Ru)\,dt$ is the **LQR**, the optimal quadratic regulator.

When the full state is not measured, an **observer (Luenberger or Kalman)** estimates it; the **separation principle** lets you design controller and observer independently.

```plot
{"title": "Pole location sets damping/speed of response", "xLabel": "t (s)", "yLabel": "state x1", "xRange": [0,6], "yRange": [-0.3,1.1], "grid": true, "functions": [{"expr": "exp(-1.0*x)*cos(2*x)", "label": "poles at -1 +- 2j", "color": "#2563eb"}, {"expr": "exp(-2.0*x)", "label": "real pole at -2", "color": "#16a34a"}]}
```

```python
import numpy as np
from scipy.signal import place_poles
A=np.array([[0,1.0],[0,0]]); B=np.array([[0],[1.0]])   # double integrator
des=np.array([-2+2j, -2-2j])                            # desired poles
K=place_poles(A,B,des).gain_matrix
print("feedback gain K =", K.round(2))
print("closed-loop poles:", np.linalg.eigvals(A-B@K).round(2))
```

**Next:** running it all in real time.
