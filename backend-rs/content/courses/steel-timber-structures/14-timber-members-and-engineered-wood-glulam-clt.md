# Timber members and engineered wood (glulam, CLT)

Sawn timber members follow the same member logic as steel - just with
timber's rules. A timber **beam** is checked for bending
(`sigma_m,d <= f_m,d`), shear, bearing (compression perpendicular to
grain at supports), and deflection (creep matters, so a final deflection
uses a creep factor k_def). A timber **column** buckles like a steel one,
governed by slenderness, with a buckling factor k_c reducing the
compressive strength.

But sawn timber is limited by the tree: sizes are modest, long spans warp
and check, and defects cap the strength. **Engineered wood** overcomes
this by breaking wood down and re-gluing it, so defects are dispersed and
you can build large, dimensionally-stable members:

- **Glulam (glued laminated timber)** - many thin **laminations** glued
  face-to-face with the grain all running **lengthwise**. You can curve
  it, taper it, and span far - the material of choice for large timber
  roofs and arches. Strength classes like **GL24h / GL28h / GL32h**
  (homogeneous) or **GL...c** (combined, stronger laminations on the
  outside where bending stress peaks).
- **CLT (cross-laminated timber)** - layers glued in **alternating
  perpendicular directions** (like plywood at a large scale). The
  crossing makes it a **two-way panel** - strong and stiff in both
  directions and dimensionally stable - so it works as walls and floor
  **slabs**, the basis of modern **mass-timber** mid-rise buildings.
- **LVL, I-joists** - veneer- and web-based products for joists and beams.

The trade-off: engineered wood is stronger, larger, more predictable, and
more sustainable (it stores carbon), but costs more and depends on the
glue lines and factory quality control.

```mermaid
graph TD
    SAWN["Sawn timber limited by tree"] --> ENG["Engineered wood re glued"]
    ENG --> GLULAM["Glulam laminations all lengthwise"]
    ENG --> CLT["CLT layers alternating perpendicular"]
    ENG --> LVL["LVL and I joists"]
    GLULAM --> SPAN["Long spans beams and arches"]
    CLT --> PANEL["Two way panels walls and floors"]
    PANEL --> MASS["Mass timber mid rise buildings"]
```

Worked example - bending check of a glulam beam, GL28h:

```text
Glulam beam GL28h:  f_m,k = 28 MPa
Rectangular section b x h = 140 x 450 mm, simply supported span 6.0 m.
Service class 1, medium-term load: k_mod = 0.80, gamma_M = 1.25 (glulam).
Design moment from loads:  M_d = 42 kN.m (given).

Section modulus:
    W = b * h^2 / 6 = 140 * 450^2 / 6 = 4.725e6 mm^3

Design bending stress:
    sigma_m,d = M_d / W = 42e6 / 4.725e6 = 8.9 MPa

Design bending strength:
    f_m,d = k_mod * f_m,k / gamma_M = 0.80 * 28 / 1.25 = 17.9 MPa

Utilization:
    sigma_m,d / f_m,d = 8.9 / 17.9 = 0.50  -> OK (50% utilised)

A 140 x 450 glulam beam spans 6 m at half its bending capacity - a span
and depth that sawn timber of the same grade could not reliably reach.
```

Remember: sawn timber follows normal member checks but is capped by the
tree; glulam re-glues laminations lengthwise for long-span beams, and CLT
cross-laminates into two-way panels for walls and floors - the backbone
of mass-timber construction.
