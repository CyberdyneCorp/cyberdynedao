# Loads, supports and free-body diagrams

Every analysis starts by replacing the real world with a **model**: the
**loads** acting, the **supports** holding the structure, and the reaction
forces those supports supply. The tool that makes this rigorous is the
**free-body diagram (FBD)** - an isolated sketch of the structure with
every external force and reaction drawn on it.

**Loads** come in families the codes define. ABNT NBR 6120 gives permanent
(dead) and variable (live) loads; NBR 6123 gives wind. Common idealizations:

- **Point (concentrated) load** P - a single force, in kN.
- **Distributed load** w - force per length, in kN per m; its resultant is
  the area under the diagram, acting through its centroid.
- **Moment (couple)** M - a pure twisting action, in kN times m.

**Supports** are classified by what they restrain, which sets how many
**reaction components** they contribute:

- **Roller** - resists one force (normal to the surface). 1 reaction.
- **Pin (hinge)** - resists force in two directions, but not moment. 2.
- **Fixed** - resists two forces and a moment. 3 reactions.

```mermaid
graph TD
    STRUCT["Real structure and loads"] --> MODEL["Idealize loads and supports"]
    MODEL --> FBD["Draw free body diagram"]
    FBD --> EQ["Apply equilibrium equations"]
    EQ --> RX["Sum Fx equals zero"]
    EQ --> RY["Sum Fy equals zero"]
    EQ --> RM["Sum M equals zero"]
    RM --> REACT["Support reactions solved"]
```

A planar (2D) structure has exactly **three equilibrium equations**: the
sum of horizontal forces, the sum of vertical forces, and the sum of
moments about any point are each zero. Solve them for the reactions.

**Worked example - simply supported beam.** A 6 m beam is pinned at A (left)
and on a roller at B (right). A 12 kN point load sits 2 m from A.

```text
Given:  span L = 6 m, load P = 12 kN at x = 2 m from A
        A = pin (Ax, Ay), B = roller (By, vertical)

Sum Fx = 0:   Ax = 0

Sum M about A = 0  (counterclockwise positive):
        By * 6  -  12 * 2  =  0
        By = 24 / 6 = 4 kN  (up)

Sum Fy = 0:   Ay + By - 12 = 0
        Ay = 12 - 4 = 8 kN  (up)

Check, Sum M about B:  12*(6-2) - Ay*6 = 48 - 48 = 0  OK
```

The load closer to A throws more reaction onto A - exactly what intuition
expects. Get the FBD and reactions right and the rest of the analysis
follows; get them wrong and everything downstream is wrong.
