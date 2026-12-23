
# Thermodynamic integration

Thermodynamic integration (TI) takes the same $\lambda$ path but integrates the
*derivative* of the free energy rather than exponential averages:

$$\Delta G = \int_0^1 \left\langle \frac{\partial H}{\partial \lambda} \right\rangle_\lambda \, d\lambda$$

At each $\lambda$ window we run a simulation and average $\partial H/\partial
\lambda$; the curve is then numerically integrated (trapezoidal or Gaussian
quadrature). TI is conceptually simple and the integrand is well-behaved, but
needs enough windows to resolve curvature, especially where the integrand spikes
near the endpoints when atoms appear or vanish.

```plot
{"title": "Typical ⟨∂H/∂λ⟩ integrand over the λ path", "xLabel": "λ", "yLabel": "⟨∂H/∂λ⟩ (kcal/mol)", "xRange": [0, 1], "yRange": [-2, 6], "grid": true, "functions": [{"expr": "5*exp(-8*x) - 1", "label": "integrand vs λ", "color": "#16a34a"}]}
```

The endpoint singularity — a vanishing atom's Lennard-Jones term blowing up — is
tamed by **soft-core potentials** that smoothly remove interactions:

```mermaid
flowchart LR
  L0["λ=0 full interaction"] --> SC["soft-core scaling of LJ & Coulomb"] --> L1["λ=1 decoupled atom"]
```

TI and FEP are two views of the same path; the choice of *estimator* (next
lesson) often matters more than TI-vs-FEP.

**Next:** optimal estimators — BAR and MBAR.
