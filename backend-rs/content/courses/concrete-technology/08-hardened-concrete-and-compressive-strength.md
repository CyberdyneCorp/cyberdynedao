# Hardened concrete and compressive strength

Hardened concrete is **strong in compression, weak in tension** - roughly ten
times weaker in tension than compression - which is exactly why we combine it
with steel reinforcement that carries the tension. Its defining property is the
**characteristic compressive strength, f_ck**: the value below which no more than
5% of results are expected to fall.

Strength is verified by crushing standard **specimens** cured and tested at a
set age (usually **28 days**, when most hydration has occurred):

```text
Compressive strength from a crushed cylinder:
    fc = F / A
      F = maximum load at failure (N)
      A = cross-sectional area (mm^2)

Example: 150 mm diameter cylinder, fails at 636 kN
    A  = pi/4 x 150^2 = 17671 mm^2
    fc = 636000 / 17671 = 36.0 MPa
```

Two specimen shapes are used and they are not equal: a **cylinder** (150 x 300
mm, common in Brazil/ACI) reads lower than a **cube** (150 mm, common in
Europe). A rule of thumb is `f_cylinder ~ 0.80 x f_cube`, so a C25/30 in
Eurocode notation means 25 MPa cylinder / 30 MPa cube.

Strength develops over time as hydration continues:

- **Early (1-7 days)** - fast gain, driven by C3S; governs formwork stripping.
- **28 days** - the reference age for f_ck.
- **Beyond** - slow continued gain, especially with slag or fly ash.

Other hardened properties scale with strength: tensile strength (about
`0.3 x f_ck^(2/3)` MPa), and the **elastic modulus** (stiffness), which controls
deflections - Eurocode uses roughly `E ~ 22000 x (f_cm/10)^0.3` MPa.

```mermaid
graph TD
    MIX["Hardened concrete"] --> COMP["Strong in compression"]
    MIX --> TENS["Weak in tension"]
    TENS --> STEEL["Add steel reinforcement for tension"]
    COMP --> SPEC["Crush standard specimens"]
    SPEC --> AGE["Test at 28 days"]
    AGE --> FCK["Characteristic strength f_ck"]
    FCK --> E["Elastic modulus and deflection"]
```

Remember: f_ck at 28 days from crushed specimens is the contract number, concrete
carries compression while steel carries tension, and specimen shape changes the
value - always state cylinder or cube.
