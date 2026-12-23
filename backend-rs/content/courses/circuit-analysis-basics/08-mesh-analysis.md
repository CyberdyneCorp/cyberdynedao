\
# Mesh analysis

**Mesh analysis** is the dual of nodal analysis: instead of node voltages it
solves for **mesh (loop) currents**, applying KVL systematically. A *mesh* is a
loop with no other loop inside it (think of the open "window panes" of a planar
circuit).

**Recipe**
1. Assign a circulating current ($I_1, I_2, \dots$) to each mesh, all in the same
   direction (say clockwise).
2. Write **KVL** around each mesh. The current through a resistor *shared* by two
   meshes is the **difference** of the two mesh currents.
3. Solve for the mesh currents; branch currents follow.

For two meshes sharing a middle resistor $R_2$, driven by source $V_s$ in mesh 1,
KVL gives:

$$V_s = I_1 R_1 + (I_1 - I_2)R_2, \qquad 0 = (I_2 - I_1)R_2 + I_2 R_3.$$

In matrix form this is $\mathbf{R}\,\mathbf{i} = \mathbf{v}$, with $\mathbf{R}$
the symmetric **resistance matrix**: diagonal = sum of resistances in a mesh,
off-diagonal = minus the shared resistance.

```mermaid
flowchart LR
  M1["Mesh 1: I1 (Vs, R1)"] -->|"shared R2 carries I1 - I2"| M2["Mesh 2: I2 (R3)"]
```

**Which to choose?** Nodal scales with the number of nodes; mesh with the number
of meshes. Pick whichever yields fewer equations. Both are exact and rest only
on Kirchhoff's laws.

**Next:** replacing a whole network with one source and one resistor.
