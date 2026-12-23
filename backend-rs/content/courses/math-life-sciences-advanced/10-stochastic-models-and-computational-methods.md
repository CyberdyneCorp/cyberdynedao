
# Stochastic models and computational methods

When molecule numbers are small — a handful of mRNA copies, a few transcription
factors — randomness is not noise to be averaged away but a driver of biology.
Deterministic ODEs assume large, continuous concentrations; at low copy number
we need **stochastic models** where reactions fire as discrete random events. The
**Gillespie algorithm** (the stochastic simulation algorithm, SSA) generates
exact sample trajectories of such a chemical reaction network, capturing
intrinsic noise in gene expression and the bursty, switch-like behaviour ODEs
miss.

Modern quantitative biology leans heavily on **scientific computing and machine
learning**. Hard models are calibrated by **Bayesian inference** — MCMC or, when
the likelihood is intractable, **approximate Bayesian computation (ABC)** — to
get full posterior distributions over parameters rather than point estimates.
**Universal differential equations** and **physics-informed neural networks**
embed neural networks inside mechanistic ODEs to learn unknown terms from data.
**Surrogate / emulator** models (Gaussian processes, neural nets) replace
expensive simulators for fast inference and design, and deep learning now
predicts structure and dynamics across biology.

```plot
{"title": "Stochastic vs deterministic trajectory (schematic mean)", "xLabel": "time", "yLabel": "molecule count", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "20*(1 - exp(-0.5*x))", "label": "ODE mean; SSA fluctuates around it", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  Data[Biological data] --> Inf[Bayesian inference / ABC / MCMC]
  Model[Mechanistic ODE plus neural term] --> Inf
  Inf --> Post[Posterior over parameters]
  Post --> Sim[Simulate and predict]
```

**Next:** a final quiz on advanced quantitative biology.
