
# Frequency response and the magnification factor

For $m\ddot x+c\dot x+kx=F_0\cos\omega t$, substitute the steady-state ansatz $x=X\cos(\omega t-\phi)$. With $r=\omega/\omega_n$ the **dynamic magnification factor** is
$$M(r)=\frac{X}{X_{st}}=\frac{1}{\sqrt{(1-r^2)^2+(2\zeta r)^2}}, \qquad X_{st}=F_0/k,$$
and the phase lag
$$\phi=\tan^{-1}\!\frac{2\zeta r}{1-r^2}.$$
Three regimes: at $r\ll 1$ the response is stiffness-controlled ($M\to 1$, $\phi\to 0$); near $r=1$ it is damping-controlled with the peak $M_{max}\approx 1/(2\zeta)$ at $r=\sqrt{1-2\zeta^2}$; at $r\gg 1$ it is mass-controlled ($M\to 1/r^2$, $\phi\to 180^\circ$). The 90-degree phase crossing at $r=1$ is the cleanest experimental marker of resonance.

```plot
{"title": "Magnification factor for several damping ratios", "xLabel": "r = omega/omega_n", "yLabel": "M(r)", "xRange": [0,3], "yRange": [0,6], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2 + (0.1*x)^2)", "label": "zeta=0.05", "color": "#dc2626"}, {"expr": "1/sqrt((1-x^2)^2 + (0.4*x)^2)", "label": "zeta=0.2", "color": "#2563eb"}, {"expr": "1/sqrt((1-x^2)^2 + (x)^2)", "label": "zeta=0.5", "color": "#16a34a"}]}
```

```python
import numpy as np
zeta = 0.05
r = np.linspace(0.01, 3, 600)
M = 1/np.sqrt((1-r**2)**2 + (2*zeta*r)**2)
r_peak = np.sqrt(1-2*zeta**2)
print(f"peak M={M.max():.2f} near r={r_peak:.3f}; 1/(2z)={1/(2*zeta):.1f}")
```

**Next:** turning amplitude into transmitted force — isolation.
