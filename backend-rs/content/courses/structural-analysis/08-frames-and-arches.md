# Frames and arches

**Frames** are structures whose members are joined rigidly (moment
connections), so unlike trusses their members carry **axial force, shear
AND bending moment** together. A portal frame - two columns and a beam - is
the archetype of a building bay. Determinacy uses the same counting idea,
now with 3 conditions per rigid joint; **internal hinges** each release one
moment and add an equation of condition (Sum M = 0 at the hinge).

**Arches** turn the problem on its head. A curved arch carries load mainly
by **axial compression** pushed along its shape, developing outward
**horizontal thrust** at the supports. A **three-hinged arch** (hinges at
both supports and the crown) is statically determinate: three global
equilibrium equations plus the condition that moment is zero at the crown
hinge give the four unknowns (two components at each support).

If an arch is shaped so that bending moment is **zero everywhere** under a
given load, that shape is the **funicular** (a parabola for uniform load, a
catenary for self-weight). Real masonry and concrete arches are designed
close to the funicular so the material stays in compression - the reason
they span so far in stone.

```mermaid
graph TD
    LOAD["Applied loads"] --> TYPE{"Rigid frame or arch"}
    TYPE -->|"frame"| FRAME["Members carry N V and M"]
    TYPE -->|"arch"| ARCH["Curve carries axial compression"]
    ARCH --> THRUST["Horizontal thrust at supports"]
    FRAME --> HINGE["Internal hinges add conditions"]
    ARCH --> CROWN["Crown hinge, moment equals zero"]
    THRUST --> FUNIC["Funicular shape, minimal bending"]
    CROWN --> FUNIC
```

**Worked example - three-hinged arch thrust.** A three-hinged parabolic
arch spans L = 20 m with rise h = 5 m and carries a total uniform load
w = 10 kN per m. By symmetry each vertical reaction is w*L/2. The horizontal
thrust follows from moment = 0 at the crown hinge.

```text
Given:  L = 20 m, rise h = 5 m, w = 10 kN/m
        Vertical reactions:  Va = Vb = w*L/2 = 10*20/2 = 100 kN

Take the LEFT half, moment about the crown hinge C = 0:
        Va*(L/2) - w*(L/2)*(L/4) - H*h = 0
        100*10  -  10*10*5       - H*5 = 0
        1000    -  500           - H*5 = 0
        H = 500 / 5 = 100 kN  (horizontal thrust at each support)

General result for a parabolic arch under UDL:  H = w*L^2 / (8*h)
        Check:  10 * 400 / (8*5) = 4000/40 = 100 kN  OK
```

Note how a **flatter** arch (smaller rise h) needs a **larger** thrust H -
which is why shallow arches push their abutments hard and demand robust
foundations or ties. Frames and arches are where axial and bending action
combine; understanding both prepares the ground for indeterminate analysis.
