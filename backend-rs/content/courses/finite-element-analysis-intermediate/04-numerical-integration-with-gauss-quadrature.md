
# Numerical integration with Gauss quadrature

Element matrices are integrals of shape-function products over the reference
element. Closed forms exist only for simple cases, so FEM uses **Gauss-Legendre
quadrature**: approximate the integral by a weighted sum at clever sample points.

$$\int_{-1}^{1} g(\xi)\,d\xi \approx \sum_{p=1}^{m} w_p\, g(\xi_p).$$

An $m$-point Gauss rule integrates polynomials up to degree $2m-1$ **exactly**.
The 2-point rule ($\xi = \pm 1/\sqrt{3}$, weights $1$) handles linear-element
stiffness; quadratic elements need 3 points (in each direction). In 2D/3D the
rules are tensor products, and the determinant of the Jacobian enters the weight:
$\int_\Omega \dots\, d\Omega = \sum_p w_p (\det J)_p (\dots)_p$.

```python
import numpy as np

# Verify 2-point Gauss integrates a cubic exactly on [-1, 1]
pts = np.array([-1 / np.sqrt(3), 1 / np.sqrt(3)])
wts = np.array([1.0, 1.0])
g = lambda x: 3 * x ** 3 + 2 * x ** 2 - x + 5
gauss = np.sum(wts * g(pts))
exact = 4.0 / 3 + 10          # integral of g on [-1,1]
print(f"Gauss = {gauss:.6f}, exact = {exact:.6f}")
```

```plot
{"title": "Quadrature error vs number of Gauss points", "xLabel": "number of points m", "yLabel": "log10 integration error", "xRange": [1, 6], "yRange": [-12, 0], "grid": true, "functions": [{"expr": "1 - 3*x", "label": "error falls sharply with m", "color": "#dc2626"}]}
```

**Reduced integration** (fewer points) speeds the solve and can soften
over-stiff elements, but too few points causes spurious **hourglass** zero-energy
modes — a real pitfall in practice.

**Next:** assembling a 2D structural element with the B-matrix.
