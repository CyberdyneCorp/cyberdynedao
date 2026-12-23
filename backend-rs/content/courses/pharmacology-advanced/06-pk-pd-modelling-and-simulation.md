
# PK/PD modelling and simulation

**PK/PD modelling** links the time course of concentration (PK) to the time
course of effect (PD), letting us predict regimens rather than guess them.
Effect is commonly described by an **$E_{max}$ model**,
$E = \frac{E_{max} \cdot C}{EC_{50} + C}$, or its sigmoidal Hill form. When
effect lags concentration, an **effect-compartment** (hysteresis) or
**indirect-response** model captures the delay between plasma level and
biological turnover.

For antimicrobials, **PK/PD indices** decide dosing: $\beta$-lactams are
*time-dependent* (maximise the time above MIC), while aminoglycosides and
fluoroquinolones are *concentration-dependent* (maximise $C_{max}/MIC$ or
$AUC/MIC$). The modern workhorse is **population PK (NONMEM, Monolix,
nlmixr2)**: nonlinear mixed-effects models that separate **fixed effects**
(covariates like weight, renal function) from **random effects**
(between-patient variability), enabling **Bayesian** individualised dosing from
sparse samples and **clinical-trial simulation**.

```plot
{"title": "Emax pharmacodynamic model (Hill cooperativity, n=2)", "xLabel": "concentration / EC50", "yLabel": "fraction of Emax", "xRange": [0,8], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "sigmoidal Emax", "color": "#2563eb"}]}
```

**Next:** AI and computational drug discovery.
