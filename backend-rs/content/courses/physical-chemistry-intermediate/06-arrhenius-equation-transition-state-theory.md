
# Arrhenius equation & transition state theory

Rate constants rise steeply with temperature because molecules must surmount an
energy barrier. The **Arrhenius equation** captures this:

$$k = A\,e^{-E_a / RT},$$

where $E_a$ is the **activation energy** and $A$ the pre-exponential (frequency)
factor. Taking logs, $\ln k = \ln A - E_a/(RT)$, so $\ln k$ versus $1/T$ is
linear with slope $-E_a/R$. The Boltzmann factor $e^{-E_a/RT}$ — the fraction of
collisions with enough energy — grows rapidly with $T$:

```plot
{"title": "Fraction of collisions exceeding the barrier vs temperature", "xLabel": "temperature T (relative)", "yLabel": "exp(−Ea/RT)", "xRange": [0.5, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-3/x)", "label": "exp(−Ea/RT)", "color": "#dc2626"}]}
```

**Transition state theory (TST)** refines this picture: reactants pass through
an activated complex at the saddle point of the potential energy surface, and the
rate is governed by the Gibbs energy of activation via the Eyring equation,
$k = (k_B T/h)\,e^{-\Delta^\ddagger G/RT}$. A **catalyst** speeds a reaction by
lowering $E_a$ (offering a new pathway), not by changing $\Delta_r G$ or $K$.

```mermaid
flowchart LR
  R["Reactants"] -->|"climb Ea"| TS["Transition state (saddle point)"]
  TS -->|"descend"| P["Products"]
  CAT["Catalyst"] -.->|"lowers Ea"| TS
```

**Next:** how elementary steps combine into observed kinetics — mechanisms.
