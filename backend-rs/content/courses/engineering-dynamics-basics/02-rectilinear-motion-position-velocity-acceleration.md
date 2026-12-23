
# Rectilinear motion: position, velocity, acceleration

For motion along a line, sign carries direction. Position $x(t)$, velocity $v=\dot x$, and acceleration $a=\dot v$ are all signed scalars. A useful chain-rule identity removes time when you know $a$ as a function of $x$:
$$a\,dx = v\,dv \;\Rightarrow\; v^2 = v_0^2 + 2\!\int a\,dx.$$
For constant $a$ this collapses to $v^2=v_0^2+2a(x-x_0)$.

Reading a velocity-time graph: the **slope** is acceleration, the **area** under it is displacement. A particle can have positive position, negative velocity (moving back toward the origin) and positive acceleration (slowing that retreat) all at once — sign of each quantity is independent.

Worked example: a car brakes from $v_0=25\,$m/s at $a=-6\,$m/s$^2$. Stopping distance $d=v_0^2/(2|a|)=625/12\approx 52\,$m, stopping time $t=v_0/|a|\approx 4.2\,$s.

```plot
{"title": "Braking velocity vs time", "xLabel": "t (s)", "yLabel": "v (m/s)", "xRange": [0,5], "yRange": [0,25], "grid": true, "functions": [{"expr": "25 - 6*x", "label": "v = v0 - |a| t", "color": "#dc2626"}]}
```

```python
import numpy as np
v0, a = 25.0, -6.0
t = np.linspace(0, v0/abs(a), 200)
v = v0 + a*t
x = v0*t + 0.5*a*t**2          # displacement
print(f"stop time {t[-1]:.2f}s, distance {x[-1]:.1f}m")
```

**Next:** motion in a plane and curved paths.
