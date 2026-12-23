# Soil classification (USCS/SUCS, ABNT)

Classification puts a soil in a named group so engineers share a common
language and can anticipate behavior. The dominant system is the **Unified
Soil Classification System (USCS)**, known in Brazil as **SUCS** and
standardized for laboratory identification in **ABNT NBR 6502 / NBR 7181**.

The first split uses the **No. 200 sieve (0.075 mm)**:

- If **less than 50 percent passes** No. 200, the soil is **coarse
  grained** (gravel G or sand S). Judge it by grain-size shape:
  well graded (W) or poorly graded (P) using Cu and Cc.
- If **50 percent or more passes** No. 200, the soil is **fine grained**
  (silt M or clay C), and you judge it on the **plasticity chart** using
  LL and PI.

The USCS uses a **two-letter symbol**: a prefix for the dominant type and
a suffix for the grading or plasticity.

```text
Prefix              Suffix
  G  gravel           W  well graded
  S  sand             P  poorly graded
  M  silt             M  silty fines
  C  clay             C  clayey fines
  O  organic          L  low plasticity  (LL < 50)
  Pt peat             H  high plasticity  (LL >= 50)

Examples:  SW  well graded sand
           GP  poorly graded gravel
           CL  low-plasticity clay      CH  high-plasticity clay
           ML  low-plasticity silt      MH  high-plasticity silt
```

The **plasticity chart** separates clays from silts with the **A-line**:

```text
A-line:   PI = 0.73 * (LL - 20)

Worked example:  LL = 52,  PI = 28
A-line PI at LL = 52:  0.73 * (52 - 20) = 0.73 * 32 = 23.4
Measured PI = 28 > 23.4  ->  plots ABOVE the A-line  ->  clay (C)
LL = 52 >= 50  ->  high plasticity (H)   =>   group symbol CH
```

```mermaid
graph TD
    SOIL["Soil sample"] --> SIEVE["Percent passing No 200"]
    SIEVE -->|"less than 50"| COARSE["Coarse grained G or S"]
    SIEVE -->|"50 or more"| FINE["Fine grained M or C"]
    COARSE --> GRAD["Grading Cu and Cc gives W or P"]
    FINE --> CHART["Plasticity chart A line"]
    CHART --> ABOVE["Above A line clay C"]
    CHART --> BELOW["Below A line silt M"]
```

Remember: coarse soils are classified by *grain size*, fine soils by
*plasticity*. The A-line and the LL = 50 boundary place the fines on the
chart, and NBR 6502 gives the Brazilian terminology.
