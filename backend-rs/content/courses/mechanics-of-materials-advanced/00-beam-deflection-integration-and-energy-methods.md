
# Beam deflection: integration and energy methods

Strength limits stress; **serviceability** limits deflection. The elastic curve
$v(x)$ of a beam follows the **Euler-Bernoulli** equation:

$$EI\,\frac{d^2 v}{dx^2} = M(x).$$

Integrate twice and apply boundary conditions to get slope and deflection. A
cantilever of length $L$ with an end load $P$ deflects at the tip by:

$$\delta_{\text{tip}} = \frac{P L^3}{3 E I}.$$

The cubic dependence on $L$ dominates — doubling the span makes it eight times
softer.

```plot
{"title": "Cantilever tip deflection vs span (PL^3/3EI)", "xLabel": "span L (m)", "yLabel": "tip deflection delta (mm)", "xRange": [0, 3], "yRange": [0, 60], "grid": true, "functions": [{"expr": "2.2*x^3", "label": "delta = P L^3 / (3 E I)", "color": "#2563eb"}]}
```

**Energy methods** are often faster for complex loads. **Castigliano's second
theorem** gives a deflection as the partial derivative of strain energy with
respect to the corresponding load:

$$\delta_i = \frac{\partial U}{\partial P_i}, \qquad
U = \int \frac{M(x)^2}{2EI}\,dx.$$

```python
import numpy as np
from scipy.integrate import quad

P, L, E, I = 1000.0, 2.0, 200e9, 1e-6
# Castigliano: delta = (1/EI) * integral( M * dM/dP ) dx ; M = -P x for cantilever
integrand = lambda x: (-P*x)*(-x)/(E*I)
delta, _ = quad(integrand, 0, L)
print(f"delta_tip = {delta*1e3:.3f} mm  (closed form {P*L**3/(3*E*I)*1e3:.3f} mm)")
```

Superposition of tabulated cases handles most practical beams.

**Next:** how stress looks on rotated planes — transformation and Mohr's circle.
