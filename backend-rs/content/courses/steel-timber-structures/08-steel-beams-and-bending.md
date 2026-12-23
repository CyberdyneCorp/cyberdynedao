# Steel beams and bending

A **beam** carries load transverse to its axis, resisting it in
**bending** (and shear). The bending stress across the depth is
`sigma = M * y / I` - zero at the neutral axis, maximum at the extreme
fibres. First yield happens when the outer fibre reaches f_y, at the
**elastic moment**:

`M_el = W_el * f_y`   where `W_el = I / c` (elastic section modulus)

But steel is ductile: after the outer fibre yields, yielding spreads
inward until the **whole section** is plastic - a **plastic hinge**. The
full capacity is the **plastic moment**:

`M_pl = W_pl * f_y`   where W_pl is the plastic section modulus

The ratio `W_pl / W_el` is the **shape factor** - about **1.15** for an
I-section, **1.5** for a solid rectangle. It is the reserve strength
between first yield and full plastification, and it is why steel beam
design uses M_pl (for **compact** sections that can reach it).

The catch: a slender I-beam bent about its strong axis can fail early by
**lateral-torsional buckling (LTB)** - the compression flange, unbraced,
buckles sideways and twists the beam, just as a column flange would. The
resistance drops with the **unbraced length** L_b. You prevent LTB by
**bracing the compression flange** (a floor slab, purlins, or discrete
restraints) so the beam can develop its full M_pl.

So a beam must be checked for: **bending** (M_pl if compact and braced,
reduced if not), **shear** (carried mostly by the web), **deflection**
(a serviceability limit, e.g. span/360), and **LTB** if the compression
flange is unrestrained.

```mermaid
graph TD
    LOAD["Transverse load"] --> BEND["Bending moment M"]
    BEND --> EL["Elastic moment M_el equals W_el f_y"]
    EL --> PL["Plastic moment M_pl equals W_pl f_y"]
    PL --> COMPACT["If compact and braced"]
    COMPACT --> LTB["Else lateral torsional buckling"]
    LOAD --> SHEAR["Shear carried by web"]
    LOAD --> DEFL["Deflection serviceability limit"]
```

Worked example - elastic vs plastic moment of an IPE 300, S355:

```text
IPE 300, grade S355 (f_y = 355 MPa), fully braced compression flange.
Section moduli from tables (major axis):
    W_el = 557 000 mm^3
    W_pl = 628 000 mm^3

Elastic moment (first yield at extreme fibre):
    M_el = W_el * f_y = 557 000 * 355 = 197.7e6 N.mm = 197.7 kN.m

Plastic moment (full section plastified, the design capacity if compact):
    M_pl = W_pl * f_y = 628 000 * 355 = 222.9e6 N.mm = 222.9 kN.m

Shape factor:
    W_pl / W_el = 628 000 / 557 000 = 1.13   (typical for an I-section)

The plastic reserve gives about 13% more moment capacity than first
yield - available only because the compression flange is braced against
lateral-torsional buckling. If it were unbraced over a long span, LTB
would cap the resistance below M_pl.
```

Remember: a compact, laterally-braced steel beam reaches its plastic
moment M_pl = W_pl * f_y; leave the compression flange unbraced and
lateral-torsional buckling steals that capacity.
