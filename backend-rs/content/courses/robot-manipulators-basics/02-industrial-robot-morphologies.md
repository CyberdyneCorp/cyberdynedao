
# Industrial robot morphologies

Industrial arms come in a handful of standard **morphologies**, each a different
arrangement of revolute and prismatic joints tuned to a class of tasks.

- **Articulated (6R)** — the classic anthropomorphic arm (KUKA, ABB, FANUC).
  Six revolute joints give a large, dexterous workspace; the default for welding,
  painting and general handling.
- **SCARA (RRP)** — two parallel revolute joints plus a vertical slider. Stiff
  vertically, compliant in the horizontal plane: ideal for fast pick-and-place
  and assembly (peg-in-hole).
- **Cartesian / gantry (PPP)** — three orthogonal linear axes. Simple kinematics
  and high accuracy over large flat areas (machining, 3-D printing, palletizing).
- **Delta (parallel)** — three arms driven from the base move a light platform;
  closed loops give very high speed and acceleration for packaging.

```mermaid
flowchart TB
    R[Industrial manipulators] --> A[Serial / open chain]
    R --> P[Parallel / closed chain]
    A --> AR[Articulated 6R]
    A --> SC[SCARA RRP]
    A --> CA[Cartesian PPP]
    P --> DE[Delta]
    P --> HX[Hexapod / Stewart]
```

Serial arms trade stiffness and speed for reach and dexterity; parallel robots
do the opposite. The reachable region — the **workspace** — and the payload set
the choice as much as the kinematics.

**Next:** workspace, degrees of freedom and reachability.
