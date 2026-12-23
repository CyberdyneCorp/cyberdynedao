
# Equations of motion with friction

Newton's second law becomes a *solvable* problem once you commit to axes and a friction model. Coulomb (dry) friction has two regimes: static, $f\le\mu_s N$, which holds the body until the applied force overcomes it; and kinetic, $f=\mu_k N$ opposing motion once sliding, with $\mu_k<\mu_s$.

For a block pushed by force $P$ at angle $\phi$ on a horizontal surface, the normal force is $N=mg-P\sin\phi$ and, once sliding,
$$m\,a = P\cos\phi-\mu_k(mg-P\sin\phi).$$
Note that pulling up ($\phi>0$) reduces $N$ and so reduces friction — a real design lever.

```python
import numpy as np
m, g, mu_k = 5.0, 9.81, 0.30
P, phi = 40.0, np.deg2rad(20)
N = m*g - P*np.sin(phi)
a = (P*np.cos(phi) - mu_k*N)/m
print(f"N={N:.1f} N, a={a:.2f} m/s^2")   # negative a => stays at rest
```

```plot
{"title": "Acceleration vs applied force (mu_k=0.3)", "xLabel": "P (N)", "yLabel": "a (m/s^2)", "xRange": [0,80], "yRange": [-4,12], "grid": true, "functions": [{"expr": "(x - 0.3*5*9.81)/5", "label": "a = (P - mu_k m g)/m", "color": "#2563eb"}]}
```

**Next:** trading force-over-distance for energy.
