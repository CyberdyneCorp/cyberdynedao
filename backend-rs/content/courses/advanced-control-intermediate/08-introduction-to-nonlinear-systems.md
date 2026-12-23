# Introduction to nonlinear systems

Real plants are **nonlinear**: $\dot{\mathbf{x}} = \mathbf{f}(\mathbf{x},
\mathbf{u})$. They break the comfortable linear rules — superposition fails,
there can be **multiple equilibria**, limit cycles, and behaviour that depends on
the size of the input, not just its shape.

**Equilibria.** A point $\mathbf{x}^*$ where motion stops:
$\mathbf{f}(\mathbf{x}^*, \mathbf{u}^*) = \mathbf{0}$. The pendulum has two —
hanging down (stable) and balanced up (unstable).

**Linearization.** Near an equilibrium we approximate the dynamics by the
**Jacobian**, recovering a local linear model to which all our tools apply:

$$\delta\dot{\mathbf{x}} \approx A\,\delta\mathbf{x} + B\,\delta\mathbf{u},
  \quad A = \left.\frac{\partial \mathbf{f}}{\partial \mathbf{x}}\right|_{*},
  \; B = \left.\frac{\partial \mathbf{f}}{\partial \mathbf{u}}\right|_{*}.$$

The eigenvalues of this local $A$ classify the equilibrium (stable node, saddle,
focus, …) — valid **only nearby**.

**Phase portrait.** For a 2-state system we plot trajectories in the
$(x_1, x_2)$ plane. For an undamped pendulum, energy is conserved, so trajectories
near the bottom equilibrium are **closed orbits** — concentric ovals around the
centre. Here is a family of such orbits $x_2 = \pm c\sqrt{1 - x_1^2}$ (upper
halves shown), each a constant-energy contour:

```plot
{"title": "Phase portrait: closed orbits around a stable equilibrium", "xLabel": "x₁ (angle)", "yLabel": "x₂ (angular velocity)", "xRange": [-1.2, 1.2], "yRange": [-1.2, 1.2], "functions": [{"expr": "0.4*sqrt(1 - x^2)", "label": "small-energy orbit", "color": "#2563eb"}, {"expr": "0.8*sqrt(1 - x^2)", "label": "larger-energy orbit", "color": "#dc2626"}], "points": [{"x": 0, "y": 0, "label": "stable equilibrium (centre)", "color": "#16a34a", "size": 6}]}
```

Linearization is the bridge that lets the whole earlier course govern a nonlinear
plant *near its operating point* — gain scheduling stitches several such points
together.

**Next:** stability without linearizing — Lyapunov.
