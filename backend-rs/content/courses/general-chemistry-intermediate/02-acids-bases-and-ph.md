
# Acids, bases and pH

The **Bronsted–Lowry** model defines an **acid** as a proton ($\text{H}^+$)
donor and a **base** as a proton acceptor; every acid has a **conjugate base**.
Water self-ionises with $K_w = [\text{H}^+][\text{OH}^-] = 10^{-14}$ at 25 °C.

The **pH** scale compresses concentration logarithmically:

$$\text{pH} = -\log_{10}[\text{H}^+], \qquad \text{pH} + \text{pOH} = 14$$

Strong acids dissociate fully; **weak acids** only partly, with acid dissociation
constant $K_a$ (and $\text{p}K_a = -\log K_a$). The **Henderson–Hasselbalch**
equation governs buffers:

$$\text{pH} = \text{p}K_a + \log\frac{[\text{A}^-]}{[\text{HA}]}$$

A **buffer** resists pH change near pH $= \text{p}K_a$, where the ratio of
conjugate base to acid is balanced.

```mermaid
flowchart LR
  HA["weak acid HA"] -->|donate H+| AP["conjugate base A-"]
  AP -->|accept H+| HA
  W["add acid/base"] -->|buffer absorbs| HA
```

A titration of a weak acid with strong base produces the classic sigmoidal
curve, steepest at the equivalence point:

```plot
{"title": "Weak-acid titration curve (sigmoidal)", "xLabel": "volume of base added (mL)", "yLabel": "pH", "xRange": [0, 10], "yRange": [0, 14], "grid": true, "functions": [{"expr": "2+12/(1+exp(-(x-5)))", "label": "pH vs added base", "color": "#dc2626"}]}
```

**Next:** the heat that accompanies reactions.
