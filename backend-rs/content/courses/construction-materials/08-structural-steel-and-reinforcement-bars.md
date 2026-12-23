# Structural steel and reinforcement bars

Concrete is strong in compression but weak in tension; **steel** supplies
the tension capacity, and it is also the material of frames, beams and
connections. Steel is an **iron-carbon alloy** whose behaviour is defined
by its **stress-strain curve**.

Key mechanical properties, read from a tensile test:

- **Yield strength (fy)** - the stress at which the steel begins to deform
  permanently. The main design value for reinforcement.
- **Ultimate tensile strength (fu)** - the peak stress before necking.
- **Ductility** - the elongation before rupture. Steel's ability to yield
  and stretch (rather than shatter) gives structures **warning before
  failure** and is essential for seismic design.
- **Modulus of elasticity (E)** - about **200 GPa** for steel, nearly
  constant across grades; it sets stiffness, not strength.

**Reinforcement bars (rebar)** are graded by yield strength and surface:

- Brazilian NBR 7480 grades: **CA-25** (smooth, fy = 250 MPa), **CA-50**
  (ribbed, fy = 500 MPa - the standard), **CA-60** (ribbed wire, higher
  strength, often for stirrups).
- **Ribs (deformations)** create mechanical **bond** so the bar and
  concrete act together; smooth bars rely on friction only.
- ASTM A615 uses Grade 60 (fy about 420 MPa) as its common equivalent.

The elastic part of the curve follows **Hooke's law**:

```text
Elastic behaviour of steel (Hooke's law)
----------------------------------------
stress = E x strain        (below the yield point)
  sigma = E * epsilon

Worst-case check example - a CA-50 bar, 12.5 mm diameter:
  area A = pi/4 * (12.5 mm)^2 = 122.7 mm^2
  yield force = fy * A = 500 MPa * 122.7 mm^2
              = 61,350 N  ~  61.4 kN

Design (NBR 6118): fyd = fy / 1.15 = 500 / 1.15 = 435 MPa
```

```mermaid
graph TD
    LOAD["Apply tension"] --> ELASTIC["Elastic region Hooke law"]
    ELASTIC --> YIELD["Yield strength fy"]
    YIELD --> PLASTIC["Plastic deformation"]
    PLASTIC --> ULT["Ultimate strength fu"]
    ULT --> RUPT["Rupture after elongation"]
    YIELD --> DUCT["Ductility gives warning"]
```

Remember: for reinforcement the governing number is **yield strength
(fy)**, ductility gives the structure **warning before failure**, and the
**ribs bond** the bar to the concrete so the two work as one.
