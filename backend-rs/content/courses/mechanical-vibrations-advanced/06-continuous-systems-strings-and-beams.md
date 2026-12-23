
# Continuous systems: strings and beams

A real beam has infinitely many DOFs; its motion is a field $w(x,t)$ governed by a **partial** differential equation. For transverse string vibration (tension $T$, mass/length $\rho$): $T\,w_{xx}=\rho\,w_{tt}$, the wave equation, with mode frequencies $\omega_n=\frac{n\pi}{L}\sqrt{T/\rho}$ — a harmonic series, the physics of a guitar string.

For a slender **Euler-Bernoulli beam** (flexural rigidity $EI$):
$$EI\,\frac{\partial^4 w}{\partial x^4}+\rho A\,\frac{\partial^2 w}{\partial t^2}=0.$$
Separation of variables gives natural frequencies $\omega_n=(\beta_n L)^2\sqrt{\dfrac{EI}{\rho A L^4}}$, where $\beta_n L$ are roots of a transcendental frequency equation set by the boundary conditions (e.g. $\beta_n L=1.875,\,4.694,\,7.855,\dots$ for a cantilever). Unlike the string, beam overtones are **not** harmonic. These analytic modes are the benchmark against which FE models are validated.

```plot
{"title": "Cantilever beam: first three mode frequencies (relative)", "xLabel": "mode n", "yLabel": "(beta_n L)^2", "xRange": [1,3], "yRange": [0,65], "grid": true, "functions": [{"expr": "(1.875 + (x-1)*(4.694-1.875))^2", "label": "(beta L)^2 trend", "color": "#16a34a"}]}
```

```python
import numpy as np
E, I, rho, A, L = 200e9, 1e-8, 7800, 1e-4, 0.5   # steel cantilever, SI
betaL = np.array([1.875, 4.694, 7.855])
wn = betaL**2 * np.sqrt(E*I/(rho*A*L**4))
print("first 3 freqs (Hz):", (wn/(2*np.pi)).round(1))
```

**Next:** computing all this numerically with FEA.
