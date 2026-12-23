# Pharmacokinetics: compartment models and clearance

**Pharmacokinetics (PK)** is the quantitative study of how drug concentration
in plasma changes over time. The simplest description is a **one-compartment
model** with first-order elimination: after an IV dose, concentration decays
exponentially, $C(t) = C_0\,e^{-k_e t}$, where $k_e$ is the elimination rate
constant.

```plot
{"title": "First-order plasma decay", "xLabel": "time (h)", "yLabel": "concentration", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t)", "color": "#2563eb"}]}
```

Three parameters dominate. The **half-life** $t_{1/2} = \frac{\ln 2}{k_e}$ is
the time for concentration to halve; it sets dosing frequency. **Clearance**
$CL$ is the volume of plasma cleared of drug per unit time and governs the
**steady-state** level on repeated dosing. The **volume of distribution** $V_d$
relates the dose to the resulting concentration ($C_0 = \frac{Dose}{V_d}$) and
hints at how widely the drug spreads into tissues.

A key integrated measure is the **AUC** (area under the curve), the total drug
exposure, since $AUC = \frac{Dose}{CL}$. For oral drugs, **bioavailability**
$F$ is the fraction of the dose reaching circulation after first-pass
metabolism. Together these let pharmacologists predict concentrations for any
dose and schedule.

**Next:** linking those concentrations to effect.
