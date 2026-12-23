# Structural steel properties and rolled sections

Structural steel is prized for a **high strength-to-weight ratio**,
**ductility** (it deforms visibly before it fails, giving warning), and
the fact that it is **manufactured to a specification** - you know its
properties before you build. Its behavior is captured by the
**stress-strain curve** from a tension test.

Key properties, in the order the curve reveals them:

- **Modulus of elasticity** E - the slope of the initial straight
  (elastic) portion. For all structural steels E is about **200 GPa** -
  stiffness does not change with grade, only strength does.
- **Yield strength** f_y - the stress at which steel starts to deform
  permanently (plastically). This is the number most design checks use.
- **Ultimate (tensile) strength** f_u - the peak stress before necking
  and fracture.
- **Ductility** - the strain at fracture; structural steels stretch many
  percent before breaking.

Common grades name the yield strength: European **S235 / S275 / S355**
(f_y in MPa), American **A992** (f_y = 345 MPa, the standard for wide
flanges), Brazilian **ASTM A572 grade 50** and **MR250 / AR350** to NBR.

You do not machine members from blocks - you buy **rolled sections**,
standard shapes rolled hot at the mill:

- **I-sections / wide-flange (W, IPE, HE, UB, UC)** - the workhorse for
  beams and columns; material concentrated in the flanges where bending
  stress is highest.
- **Channels (C, UPN)**, **angles (L)** - bracing, ties, secondary members.
- **Hollow sections (RHS, SHS, CHS)** - closed tubes, excellent in
  compression and torsion.

Each section comes with tabulated properties: area A, second moment of
area I, elastic modulus W_el = I / c, and plastic modulus W_pl.

```mermaid
graph TD
    TEST["Tension test"] --> CURVE["Stress strain curve"]
    CURVE --> E["Modulus E about 200 GPa"]
    CURVE --> FY["Yield strength f_y"]
    CURVE --> FU["Ultimate strength f_u"]
    CURVE --> DUCT["Ductility warning before failure"]
    FY --> GRADE["Grade names f_y S235 S355 A992"]
    GRADE --> SHAPE["Rolled section I channel angle hollow"]
```

Worked example - reading a section and its yield capacity:

```text
Grade S355 steel:  f_y = 355 MPa,  E = 200 GPa
Section IPE 300 (from tables):
    A     = 5380 mm^2   (cross-sectional area)
    W_el  = 557 000 mm^3 (elastic section modulus, major axis)

Axial yield (squash) load of the gross section:
    N_pl = A * f_y = 5380 * 355 = 1 909 900 N approx 1910 kN

Elastic moment at first yield:
    M_el = W_el * f_y = 557 000 * 355 = 197.7e6 N.mm = 197.7 kN.m

Note: E is 200 GPa whether this is S235 or S355 - only f_y (and thus
the capacities above) changes with grade, not the stiffness.
```

Remember: stiffness is a constant (E about 200 GPa); grade sets the
strength; and you design with catalogue sections whose A, I and moduli
are already tabulated.
