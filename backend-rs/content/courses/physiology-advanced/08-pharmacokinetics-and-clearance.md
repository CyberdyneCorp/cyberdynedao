
# Pharmacokinetics and clearance

**Pharmacokinetics (PK)** is what the body does to a drug, summarised by
**ADME**: absorption, distribution, metabolism, excretion. After an IV bolus,
plasma concentration of a one-compartment drug falls **exponentially** by
**first-order** kinetics:

$$C(t)=C_0\,e^{-k_e t},\qquad t_{1/2}=\frac{\ln 2}{k_e}$$

Two derived parameters dominate dosing. **Volume of distribution** $V_d=Dose/C_0$
relates body load to plasma level. **Clearance** $CL=k_e\,V_d$ is the volume of
plasma cleared per unit time and sets the **maintenance dose** at steady state:
$Dose\,rate = CL \times C_{ss}$. Steady state on repeated dosing is reached after
~4–5 half-lives. High-extraction drugs are sensitive to hepatic blood flow;
renally cleared drugs scale with GFR, so dosing is adjusted in renal impairment.

```mermaid
flowchart LR
  A[Absorption] --> D[Distribution Vd]
  D --> M[Metabolism: liver enzymes]
  D --> E[Excretion: kidney]
  M --> CL[Clearance]
  E --> CL
  CL --> Dose[Maintenance dose at Css]
```

```plot
{"title": "First-order drug elimination after an IV bolus", "xLabel": "time (half-lives)", "yLabel": "plasma concentration", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t) = C0 * exp(-ke*t)", "color": "#2563eb"}]}
```

**Next:** computational and AI methods in physiology.
