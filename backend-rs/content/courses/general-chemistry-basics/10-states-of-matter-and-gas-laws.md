
# States of matter and gas laws

Matter exists as **solid**, **liquid** or **gas**, set by the balance between
**kinetic energy** (temperature) and **intermolecular forces** (dispersion,
dipole–dipole, hydrogen bonding). Phase changes — melting, vaporisation,
sublimation — absorb or release energy without changing temperature.

```mermaid
flowchart LR
  S["Solid"] -->|melt| L["Liquid"]
  L -->|vaporise| G["Gas"]
  S -->|sublime| G
  G -->|condense| L
  L -->|freeze| S
```

Gases are the simplest to model. The **ideal gas law** ties together the state
variables:

$$PV = nRT, \qquad R = 8.314\ \text{J mol}^{-1}\text{K}^{-1}$$

At fixed $n$ and $T$, **Boyle's law** gives the inverse pressure–volume curve;
at fixed $n$ and $P$, **Charles's law** makes volume rise linearly with absolute
temperature.

```plot
{"title": "Boyle's law: P inversely proportional to V", "xLabel": "volume V (L)", "yLabel": "pressure P (atm)", "xRange": [0.5, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "10/x", "label": "P = nRT/V", "color": "#16a34a"}]}
```

Real gases deviate at high pressure and low temperature, where molecular size
and attractions matter — captured by the **van der Waals equation**. Kinetic
molecular theory connects $T$ to the average kinetic energy of the particles.

**Next:** test your grasp of the foundations.
