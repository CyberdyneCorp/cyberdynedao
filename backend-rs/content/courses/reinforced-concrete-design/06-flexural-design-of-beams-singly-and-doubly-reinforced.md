# Flexural design of beams (singly and doubly reinforced)

A loaded beam bends: the top fibres shorten (compression) and the bottom
fibres lengthen (tension). We place **tension steel** near the bottom to
carry that tension and let concrete carry the compression at the top.

At ULS we assume the **rectangular stress block**: the curved concrete
compression stress distribution is replaced by a uniform stress over a
depth **a = beta1 * x** (x is the neutral-axis depth). Design rests on
**force equilibrium** and **moment equilibrium** of the cross-section.

For a **singly reinforced** rectangular section (tension steel only), the
concrete compression C balances the steel tension T:

```text
Equilibrium (ACI-style rectangular block):
  T = C
  As * fy = 0.85 * fc * b * a      ->  a = (As * fy) / (0.85 * fc * b)

Nominal moment capacity (lever arm = d - a/2):
  Mn = As * fy * (d - a / 2)

Worked example:
  b = 300 mm, d = 550 mm, fc = 25 MPa, fy = 500 MPa, As = 1600 mm^2
  a  = (1600 * 500) / (0.85 * 25 * 300) = 800000 / 6375 = 125.5 mm
  Mn = 1600 * 500 * (550 - 125.5/2)
     = 800000 * 487.3 = 389.8e6 N.mm = 389.8 kN.m
  Design capacity: phi * Mn = 0.90 * 389.8 = 350.8 kN.m
```

We want a **ductile** failure: the steel should **yield before** the
concrete crushes, giving warning (large deflection and cracking) before
collapse. This is ensured by limiting the neutral-axis depth ratio x/d.
A **tension-controlled** section (ACI) or a section with x/d below the
code limit (NBR/EC2) yields first - never over-reinforce into a sudden
concrete-crushing failure.

When the section is too small to carry the moment with tension steel
alone (x/d would exceed the limit), add **compression steel** near the
top: this is a **doubly reinforced** beam. The compression bars help the
concrete resist compression, restoring ductility and adding capacity.

```mermaid
graph TD
    LOAD["Bending moment on beam"] --> COMP["Concrete compression at top"]
    LOAD --> TENS["Steel tension at bottom"]
    COMP --> EQ["Force and moment equilibrium"]
    TENS --> EQ
    EQ --> DUCT{"Does steel yield first"}
    DUCT -->|"yes"| SINGLE["Ductile singly reinforced"]
    DUCT -->|"no"| DOUBLE["Add compression steel"]
    DOUBLE --> DUCT2["Restored ductility"]
```

Remember: solve equilibrium for the stress block, keep the neutral axis
shallow enough that steel yields first, and add compression steel when a
single layer would force a brittle section.
