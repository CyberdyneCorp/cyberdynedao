
# One-compartment pharmacokinetics

The simplest PK model treats the body as a single well-mixed **compartment**.
After an IV bolus dose, plasma concentration falls **exponentially** by
first-order elimination:

$$C(t) = C_0 \, e^{-k_e t}, \qquad C_0 = \frac{Dose}{V_d}$$

Two parameters define the system. The **volume of distribution**
$V_d = \frac{Dose}{C_0}$ is an *apparent* volume linking dose to plasma level;
large $V_d$ means extensive tissue distribution. The **elimination rate
constant** $k_e$ sets the speed of decline. The **half-life**
$t_{1/2} = \frac{0.693}{k_e}$ is the time for concentration to halve; after about
4–5 half-lives a drug is ~97% gone.

The third pillar is **clearance** $CL = k_e \cdot V_d$, the volume of plasma
cleared of drug per unit time. Clearance is the parameter that determines the
**maintenance dose**, since at steady state input rate equals $CL \cdot
C_{ss}$. Plotting $\ln C$ vs $t$ gives a straight line of slope $-k_e$.

```plot
{"title": "Plasma concentration after an IV bolus (first-order decay)", "xLabel": "time (half-lives)", "yLabel": "plasma concentration", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t) = C0 e^(-ke t)", "color": "#2563eb"}]}
```

**Next:** metabolism and Michaelis-Menten kinetics.
