# Columns and slenderness effects

A **column** is a compression member: it carries axial load down to the
foundation, usually together with **bending moments** from frame action,
eccentric loads or lateral forces. Its longitudinal bars share the
compression and, on one face, may be in tension when moment is large; the
**ties (or spirals)** hold those bars in position and stop them from
buckling outward.

For a **short column** (stocky, low slenderness), strength is governed by
the material capacity of the section. Pure axial capacity is roughly:

```text
Squash load (short column, pure axial, ACI-style):
  Pn = 0.85 * fc * (Ag - Ast) + fy * Ast

  Ag  = gross concrete area
  Ast = total area of longitudinal steel

Worked example:
  300 x 300 mm column, fc = 25 MPa, fy = 500 MPa
  Ast = 4 bars of 20 mm = 4 * 314 = 1256 mm^2
  Ag  = 300 * 300 = 90000 mm^2
  Pn = 0.85 * 25 * (90000 - 1256) + 500 * 1256
     = 21.25 * 88744 + 628000
     = 1885810 + 628000 = 2.51e6 N = 2514 kN
```

Real columns carry axial load **and** moment, so we design against an
**interaction diagram** (P-M curve): the combination of axial force and
moment must fall inside the section's capacity envelope.

**Slenderness** changes the picture. A slender column, when loaded, bows
sideways; that lateral deflection adds an extra **P-delta** moment
(axial force times the sideways displacement), which increases deflection
further - a second-order effect that can trigger **buckling** before the
material limit. Codes gauge it with the **slenderness ratio**:

```text
Slenderness ratio:  lambda = (k * l) / r

  k = effective-length factor (support conditions)
  l = unbraced length
  r = radius of gyration of the section

  Low lambda   ->  short column, second-order effects negligible
  High lambda  ->  slender column, magnify moments (P-delta) or buckling
```

When lambda exceeds the code limit, the design moment must be
**magnified** (or a full second-order analysis performed) to account for
P-delta. Slender columns are therefore weaker than their material capacity
suggests - slenderness, not crushing, may govern.

```mermaid
graph TD
    COL["Column axial load plus moment"] --> INT["Check on P M interaction diagram"]
    COL --> SLEN{"Slenderness ratio"}
    SLEN -->|"low"| SHORT["Short column material governs"]
    SLEN -->|"high"| LONG["Slender column"]
    LONG --> PD["P delta second order moment"]
    PD --> MAG["Magnify design moment"]
    MAG --> BUCK["Guard against buckling"]
```

Remember: columns resist combined axial load and moment on an interaction
diagram, ties restrain the bars, and slenderness adds P-delta moments that
can make buckling - not crushing - the governing failure.
