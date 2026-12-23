
# Strong form vs weak form

A boundary value problem is naturally stated in **strong form** — a differential
equation that must hold at *every* point. For 1D axial elasticity with stiffness
$EA$ and distributed load $f(x)$:

$$\frac{d}{dx}\!\left(EA\,\frac{du}{dx}\right) + f(x) = 0, \qquad 0 < x < L.$$

This demands a twice-differentiable $u$ — too strict for piecewise-linear FEM
fields. The fix is the **weak form**: multiply by an arbitrary **test (weight)
function** $w$, integrate over the domain, and integrate by parts. The
second derivative moves onto $w$, lowering the smoothness required of $u$:

$$\int_0^L EA\,\frac{dw}{dx}\frac{du}{dx}\,dx = \int_0^L w f\,dx + \big[w\,EA\,u'\big]_0^L.$$

The boundary term carries the **natural (Neumann)** condition (applied force /
flux); **essential (Dirichlet)** conditions (prescribed displacement) are imposed
directly and make $w$ vanish there. This is the **Galerkin** method when $w$ is
built from the same shape functions as $u$.

```mermaid
flowchart LR
  S["Strong form: PDE at every point"] --> W["Multiply by test function w"]
  W --> I["Integrate over domain"]
  I --> P["Integrate by parts"]
  P --> WF["Weak form: integral statement"]
  WF --> G["Galerkin: w from same N_i"]
```

The weak form is the launch point for the element equations: the integral splits
naturally into element-by-element contributions.

**Next:** building the simplest element — the 1D bar.
