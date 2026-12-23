
# Pharmacokinetics: compartment models

**Pharmacokinetics** (PK) describes what the body does to a drug — absorption,
distribution, metabolism, excretion (ADME) — using compartment models. The
**one-compartment** model treats the body as a single well-mixed volume $V_d$
with first-order elimination: $\frac{dC}{dt} = -k_e C$, so
$C(t) = C_0 e^{-k_e t}$, with half-life $t_{1/2} = \frac{\ln 2}{k_e}$ and
**clearance** $CL = k_e V_d$. The total exposure is
$\text{AUC} = \frac{\text{dose}}{CL}$.

Many drugs need a **two-compartment** model — a central (blood) and a peripheral
(tissue) compartment with exchange rate constants — giving a bi-exponential
decay: a fast **distribution** phase then a slower **elimination** phase. Oral
dosing adds an **absorption** rate $k_a$, producing the rise-then-fall plasma
profile. These models drive dosing-regimen design: loading and maintenance
doses are chosen so steady-state concentrations stay in the therapeutic window.
**Population PK** (nonlinear mixed-effects models, e.g. NONMEM/nlmixr) extends
this to whole patient populations with covariates like weight and renal
function.

```plot
{"title": "Oral PK profile: absorption then elimination", "xLabel": "time (h)", "yLabel": "plasma concentration", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x) - exp(-1.5*x)", "label": "C(t): ka absorption, ke elimination", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Gut -->|ka| Central[Central blood]
  Central -->|k12| Peripheral[Tissue]
  Peripheral -->|k21| Central
  Central -->|ke| Out[Eliminated]
```

**Next:** stochastic models and computational methods.
