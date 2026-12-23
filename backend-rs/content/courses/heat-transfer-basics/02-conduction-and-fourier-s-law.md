
# Conduction and Fourier's law

Conduction is governed by **Fourier's law**. In one dimension the heat flux is
proportional to the temperature gradient:

$$q''_x = -k\,\frac{dT}{dx},$$

where $k$ is the **thermal conductivity** (W/m·K), a material property. The minus
sign encodes that heat flows *down* the gradient (toward lower temperature). For
a plane wall of thickness $L$ with faces at $T_1 > T_2$ and constant $k$, the
profile is linear and the rate is

$$q = \frac{k\,A}{L}\,(T_1 - T_2).$$

Thermal conductivity spans orders of magnitude: copper $\approx 400$, aluminium
$\approx 240$, steel $\approx 50$, water $\approx 0.6$, air $\approx 0.026$, and
insulating foams $\approx 0.03$ W/m·K. Metals conduct via free electrons; gases
conduct poorly, which is why trapped air makes good insulation.

The steady linear temperature profile in a wall (face at 100°C, far face at
20°C):

```plot
{"title": "Temperature profile across a plane wall", "xLabel": "position x (m)", "yLabel": "temperature T (degC)", "xRange": [0, 0.1], "yRange": [0, 110], "grid": true, "functions": [{"expr": "100 - 800*x", "label": "T(x) linear (steady, constant k)", "color": "#dc2626"}]}
```

```python
import numpy as np
k, A, L = 50.0, 0.5, 0.1          # steel wall: W/m.K, m^2, m
T1, T2 = 100.0, 20.0              # face temperatures, degC
q = k * A * (T1 - T2) / L         # Fourier's law for a plane wall
print(f"Heat rate q = {q:.0f} W")  # -> 20000 W
```

**Next:** convection — heat carried away by a moving fluid.
