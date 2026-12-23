# The concentration-time curve and key PK parameters

Plotting plasma drug concentration against time after a dose gives the central
picture of pharmacokinetics (PK). After an IV bolus, concentration falls roughly
**exponentially** as the body clears the drug — first-order kinetics.

```plot
{"title": "Plasma concentration after IV dose", "xLabel": "Time (h)", "yLabel": "Concentration (mg/L)", "xRange": [0,10], "yRange": [0,11], "grid": true, "functions": [{"expr": "10*exp(-0.5*x)", "label": "C(t) = C0 e^(-kt)", "color": "#2563eb"}]}
```

Key parameters read off this curve:

- **C_max** — peak concentration reached.
- **t_max** — time of the peak (oral dosing).
- **AUC** — area under the curve, total exposure; proportional to dose / clearance.
- **half-life $t_{1/2}$** — time for concentration to halve, $t_{1/2}=\frac{\ln 2}{k}$.
- **Clearance (CL)** — volume of blood cleared per unit time.
- **Volume of distribution $V_d$** — apparent volume the drug occupies.

These link by $CL = k \cdot V_d$ and $t_{1/2}=\frac{0.693 \cdot V_d}{CL}$.
A long half-life allows infrequent dosing; high clearance means the drug
disappears fast and may need frequent dosing or modification.

**Next:** what makes a molecule "drug-like".
