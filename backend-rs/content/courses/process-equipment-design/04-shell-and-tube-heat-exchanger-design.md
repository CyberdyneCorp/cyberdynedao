# Shell-and-tube heat exchanger design

When you must move heat between two fluids without mixing them, the
default is a **shell-and-tube heat exchanger**: a bundle of tubes inside a
cylindrical shell. One fluid flows through the tubes, the other around
them in the shell, and heat crosses the tube wall. Their mechanical
standard is **TEMA** (the Tubular Exchanger Manufacturers Association),
which classifies front head, shell and rear head types (the familiar
codes like **BEM**, **AES**, **BEU**).

The sizing job is the **heat transfer area**. Three quantities set it:

```text
Duty:      Q = m_hot * cp_hot * (T_in - T_out)      [energy balance]

Driving    LMTD = (dT1 - dT2) / ln(dT1 / dT2)
force:       dT1, dT2 = terminal temperature differences (hot end, cold end)

Area:      Q = U * A * LMTD * F   ->   A = Q / (U * LMTD * F)
             U = overall heat transfer coefficient
             F = LMTD correction factor for multi-pass geometry (<= 1)

Worked example (counter-current, F = 1):
  Q     = 500 kW = 500000 W
  Hot:   150 C -> 90 C     Cold: 30 C -> 80 C
  dT1 = 150 - 80 = 70 C    dT2 = 90 - 30 = 60 C
  LMTD = (70 - 60) / ln(70 / 60) = 10 / 0.1542 = 64.9 C
  U     = 500 W/(m2 K)   (typical water-to-organic, fouled)

  A = 500000 / (500 * 64.9) = 15.4 m2

  With 19 mm OD tubes, 5 m long:
    area per tube = pi * 0.019 * 5 = 0.298 m2
    tubes needed  = 15.4 / 0.298 = 52 tubes
```

Real design refines this:

- **Overall coefficient U** is built from the two film coefficients, the
  tube-wall resistance and **fouling factors** on each side. Fouling is
  often the largest resistance and the reason exchangers are oversized.
- **The F factor** corrects the LMTD when the flow is not pure
  counter-current (e.g. one shell pass and two tube passes). If F falls
  below about 0.8, add shell passes or use more shells in series.
- **Which fluid goes where** matters: the dirtier, more corrosive, or
  higher-pressure fluid usually goes in the **tubes** (easier to clean,
  cheaper to build thick), the other in the shell.

```mermaid
graph LR
    Q["Duty Q from energy balance"] --> LMTD["Compute LMTD from terminals"]
    LMTD --> F["Apply F correction for passes"]
    U["Overall U with fouling"] --> AREA["Area equals Q over U LMTD F"]
    F --> AREA
    AREA --> TUBES["Choose tube size length and count"]
    TUBES --> TEMA["Select TEMA head and shell type"]
```

Remember: duty sets *how much* heat, LMTD sets the *driving force*, U and
fouling set *how hard* it is - and their ratio is the area you must build.
