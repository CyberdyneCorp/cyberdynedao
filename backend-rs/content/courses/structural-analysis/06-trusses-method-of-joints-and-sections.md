# Trusses - method of joints and sections

A **truss** is an assembly of straight members connected at joints,
idealized as **frictionless pins** and loaded **only at the joints**. Under
those assumptions each member carries **only axial force** - pure tension or
pure compression, no bending. That is why trusses (roofs, bridges, towers)
are so material-efficient.

First check **determinacy**. For a plane truss with m members, r reactions
and j joints:

```text
   m + r = 2j    ->  statically determinate (and, if stable, solvable)
   m + r > 2j    ->  statically indeterminate (extra members / redundancy)
   m + r < 2j    ->  unstable mechanism (will collapse)
```

Each joint gives 2 equations (Sum Fx = 0, Sum Fy = 0), hence the 2j.

**Method of joints** - isolate one pin at a time and enforce Sum Fx = 0 and
Sum Fy = 0. Start at a joint with at most two unknown members. It is
systematic and finds *every* member force, but you march joint to joint.

**Method of sections** - cut an imaginary line through the (up to three)
members you care about, take a free body of one side, and use all three
equilibrium equations - crucially **Sum M = 0 about a smart point** to
isolate a single unknown. It is the fast route to one specific member deep
in the truss.

```mermaid
graph TD
    TRUSS["Truss and joint loads"] --> DET["Check m plus r equals 2j"]
    DET --> REACT["Solve support reactions"]
    REACT --> CHOICE{"Which members needed"}
    CHOICE -->|"all of them"| JOINTS["Method of joints"]
    CHOICE -->|"a few, deep in"| SECT["Method of sections"]
    JOINTS --> FORCES["Member tensions and compressions"]
    SECT --> FORCES
```

**Worked example - method of joints.** A joint carries a downward 10 kN
load. Two members meet there: a horizontal member BC and a diagonal AB at
30 degrees above the horizontal.

```text
At the loaded joint (unknowns F_AB along diagonal, F_BC horizontal):

Sum Fy = 0:   F_AB * sin(30) - 10 = 0
              F_AB = 10 / 0.5 = 20 kN
              (positive assuming tension; sign tells you compression here
               if the diagonal pushes toward the joint)

Sum Fx = 0:   F_BC + F_AB * cos(30) = 0
              F_BC = -20 * 0.866 = -17.3 kN
              (negative sign = the assumed direction was wrong)
```

A **tension** result (member pulls on the joint) is conventionally positive;
a **negative** answer means the member is in **compression** - which matters
enormously, because compression members can **buckle** and are checked
against slenderness (Euler load, NBR 8800 / Eurocode 3), not just yield.
