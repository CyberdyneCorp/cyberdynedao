
# Checkerboards, mesh dependence and filtering

Solve the bare problem and two artefacts appear. **Checkerboarding** is an
alternating solid/void pattern that the low-order finite elements *over-estimate*
in stiffness — a numerical artefact, not a real structure. **Mesh dependence**
means a finer mesh produces more, thinner members rather than a converged design.

The standard cure is a **filter** with radius $r_{\min}$ that couples each element
to its neighbours, imposing a minimum length scale. A **density filter** replaces
the design density with a weighted average over a neighbourhood $N_e$:

$$\tilde{\rho}_e = \frac{\sum_{i \in N_e} w(r_{ei})\,\rho_i}{\sum_{i \in N_e} w(r_{ei})}, \qquad w(r) = \max(0,\; r_{\min} - r).$$

The hat (cone) weight falls linearly to zero at the filter radius:

```plot
{"title": "Linear (cone) filter weight", "xLabel": "distance r / rmin", "yLabel": "weight", "xRange": [0, 1.5], "yRange": [0, 1], "grid": true, "functions": [{"expr": "abs(1 - x) * 0.5 + (1 - x)*0.5", "label": "w = max(0, 1 - r/rmin)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  P["Raw density rho"] --> F["Filter radius rmin"]
  F --> T["Smoothed density rho-tilde"]
  T --> X["No checkerboards, set length scale"]
```

Filtering removes the artefacts and makes the result mesh-independent — at the
cost of a slightly blurred (grey) boundary, which projection later sharpens.

**Next:** check your understanding of the fundamentals.
