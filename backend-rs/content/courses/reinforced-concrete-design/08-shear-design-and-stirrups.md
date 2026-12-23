# Shear design and stirrups

Bending is not the only action. Near supports, **shear force** is large,
and combined shear and flexure create **diagonal tension** in the web of a
beam. Because concrete is weak in tension, this can open **diagonal
cracks** at roughly 45 degrees - a potentially **brittle** failure if
unchecked.

Shear resistance is modelled as two contributions:

- **Vc** - the shear carried by the concrete itself (aggregate interlock,
  the compression zone, dowel action of the bars).
- **Vs** - the shear carried by **shear reinforcement**, usually vertical
  **stirrups** (also called links or ties) that cross the diagonal cracks
  and carry the tension across them, like the ties of a truss.

The classic **truss analogy** pictures the cracked beam as a truss:
concrete forms diagonal compression struts, the stirrups are vertical
tension ties, and the longitudinal bars are the chords.

```text
Design condition:
  Vu <= phi * (Vc + Vs)     (ACI form)

Concrete contribution (simplified ACI):
  Vc = 0.17 * lambda * sqrt(fc) * b * d      (SI units, MPa and mm)

Stirrup contribution (vertical stirrups spaced s):
  Vs = (Av * fy * d) / s

Worked example:
  b = 300 mm, d = 550 mm, fc = 25 MPa, fy = 500 MPa
  Vc = 0.17 * 1.0 * sqrt(25) * 300 * 550 = 0.17 * 5 * 165000
     = 140250 N = 140.3 kN
  Two-leg 10 mm stirrup: Av = 2 * 78.5 = 157 mm^2, spacing s = 150 mm
  Vs = (157 * 500 * 550) / 150 = 43175000 / 150 = 287.8 kN
  phi(Vc + Vs) = 0.75 * (140.3 + 287.8) = 0.75 * 428.1 = 321.1 kN
```

If the factored shear Vu exceeds phi*(Vc + Vs), reduce the **stirrup
spacing s** (closer stirrups add capacity) or increase the section. Codes
also cap the **maximum spacing** (e.g. d/2) so every potential diagonal
crack is crossed by at least one stirrup, and require a **minimum**
amount of shear steel even where Vu is small - because shear failure gives
little warning.

```mermaid
graph LR
    VU["Shear force near support"] --> DIAG["Diagonal tension in web"]
    DIAG --> CRACK["Diagonal cracks"]
    CRACK --> VC["Concrete carries Vc"]
    CRACK --> VS["Stirrups carry Vs"]
    VC --> SUM["Total capacity Vc plus Vs"]
    VS --> SUM
    SUM --> CHK{"Is Vu below capacity"}
    CHK -->|"no"| CLOSE["Reduce stirrup spacing"]
```

Remember: shear failure is brittle, so design generously - concrete plus
stirrups must beat the factored shear, keep spacing tight enough to catch
every diagonal crack, and always provide minimum stirrups.
