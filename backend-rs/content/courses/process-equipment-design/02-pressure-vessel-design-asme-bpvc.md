# Pressure vessel design (ASME BPVC)

Most chemical plant hardware is, mechanically, a **pressure vessel**: a
container holding fluid at a pressure different from ambient. In North
America these are designed and stamped to the **ASME Boiler and Pressure
Vessel Code**, and Section **VIII Division 1** is the workhorse for
unfired vessels. The Code sets the allowable stress, the design formulas,
and the inspection and stamping rules.

The core sizing job is the **shell wall thickness**. For a thin-walled
cylinder under internal pressure, circumferential (hoop) stress governs.
The Section VIII-1 formula for the required thickness of a cylindrical
shell is:

```text
Cylindrical shell, internal pressure (ASME VIII-1, UG-27):

    t = P * R / (S * E - 0.6 * P)

  t = required wall thickness (before corrosion allowance)
  P = internal design pressure
  R = inside radius
  S = maximum allowable stress for the material at design temperature
  E = joint efficiency (weld quality: 1.0 full radiography ... 0.70 none)

Worked example:
  P = 1.72 MPa (250 psi) design pressure
  R = 0.75 m (inside radius, 1.5 m diameter vessel)
  S = 138 MPa (carbon steel SA-516-70 at temperature)
  E = 0.85 (spot radiography)

    t = (1.72 * 0.75) / (138 * 0.85 - 0.6 * 1.72)
      = 1.29 / (117.3 - 1.03)
      = 1.29 / 116.27
      = 0.0111 m  = 11.1 mm

  Add corrosion allowance (say 3 mm): t_design = 14.1 mm
  Round UP to the next standard plate: 16 mm.
```

Three ideas make this real practice, not just a formula:

- **Design pressure and temperature** are set *above* the worst operating
  case (commonly operating pressure plus a margin, and a corresponding
  temperature), because the vessel must survive upsets, not just normal
  running.
- **Corrosion allowance** is extra metal you add and expect to lose over
  the vessel's life - the pressure formula gives the metal that must
  *remain*, so you add the allowance on top.
- **Joint efficiency E** rewards weld inspection: fully radiographed welds
  let you use thinner walls than un-inspected ones.

The heads (ends) and any openings (nozzles) have their own Code rules -
an ellipsoidal or torispherical head, and **nozzle reinforcement** to
replace the metal a hole removes.

```mermaid
graph TD
    DUTY["Process duty pressure and temperature"] --> DESIGN["Set design pressure and temperature with margin"]
    DESIGN --> MAT["Pick material and allowable stress S"]
    MAT --> SHELL["Shell thickness by UG-27 formula"]
    SHELL --> CA["Add corrosion allowance"]
    CA --> HEADS["Size heads and nozzle reinforcement"]
    HEADS --> STAMP["Inspect and stamp to ASME VIII-1"]
```

Remember: the wall must hold the *design* pressure hot, keep enough metal
after a life of corrosion, and be joined by welds good enough for the
efficiency you assumed.
