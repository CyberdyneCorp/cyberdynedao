
# Free vibration and simple harmonic motion

Set $c=0$ and $F=0$: $m\ddot x + kx = 0$. The solution is pure **simple harmonic motion (SHM)**,
$$x(t) = A\cos(\omega_n t) + B\sin(\omega_n t) = X\cos(\omega_n t-\phi),$$
where $\omega_n=\sqrt{k/m}$. The constants $A,B$ (or amplitude $X$ and phase $\phi$) come from initial conditions $x(0)=x_0$, $\dot x(0)=v_0$: $A=x_0$, $B=v_0/\omega_n$, and $X=\sqrt{x_0^2+(v_0/\omega_n)^2}$.

The remarkable fact: the frequency depends only on $m$ and $k$, **not** on the amplitude. A mass pulled 1 mm or 10 mm oscillates at the same rate. Energy sloshes between kinetic ($\tfrac12 m\dot x^2$) and potential ($\tfrac12 k x^2$); the total stays constant because nothing dissipates it.

Worked number: $m=0.5\,$kg, $k=200\,$N/m gives $\omega_n=20\,$rad/s, $f_n\approx 3.18\,$Hz, $T_n\approx 0.31\,$s.

```plot
{"title": "Undamped SHM x(t) = cos(omega_n t)", "xLabel": "t (s)", "yLabel": "x", "xRange": [0,6], "yRange": [-1.2,1.2], "grid": true, "functions": [{"expr": "cos(3.14*x)", "label": "x(t)", "color": "#2563eb"}, {"expr": "0", "label": "equilibrium", "color": "#dc2626"}]}
```

```python
import numpy as np
m, k = 0.5, 200.0
wn = np.sqrt(k/m)
x0, v0 = 0.01, 0.0
t = np.linspace(0, 2, 400)
x = x0*np.cos(wn*t) + (v0/wn)*np.sin(wn*t)
print(f"fn={wn/(2*np.pi):.2f} Hz, amplitude={np.sqrt(x0**2+(v0/wn)**2)*1e3:.2f} mm")
```

**Next:** what damping does to the free response.
