\
# Nodal analysis

**Nodal analysis** solves a circuit by finding the **node voltages** (each
measured against a chosen **reference / ground** node). It is KCL applied
systematically.

**Recipe**
1. Pick a reference node (call its voltage 0).
2. Label the remaining node voltages $V_1, V_2, \dots$
3. Write **KCL** at each unknown node, expressing every branch current via Ohm's
   law as a difference of node voltages over a resistance.
4. Solve the resulting linear system.

For a single unknown node $V_1$ fed by a source $V_s$ through $R_1$ and tied to
ground through $R_2$, KCL says the current in equals the current out:

$$\frac{V_s - V_1}{R_1} = \frac{V_1}{R_2}
\;\Longrightarrow\;
V_1 = V_s\,\frac{R_2}{R_1 + R_2}.$$

(Reassuringly, that is exactly the voltage divider.) The conductance form

$$\frac{V_1}{R_1} + \frac{V_1}{R_2} = \frac{V_s}{R_1}$$

generalises directly to the matrix equation $\mathbf{G}\,\mathbf{v} = \mathbf{i}$,
where $\mathbf{G}$ is the symmetric **conductance matrix**: diagonal = sum of
conductances at a node, off-diagonal = minus the shared conductance.

```mermaid
flowchart TD
  S["Pick reference (ground)"] --> L["Label node voltages V1, V2, ..."]
  L --> K["Write KCL at each node (Ohm's law for each branch)"]
  K --> M["Assemble G v = i"]
  M --> R["Solve the linear system"]
```

Nodal analysis is the method most circuit simulators (SPICE) use internally,
because it scales cleanly to large networks.

**Next:** the dual method built on loops — mesh analysis.
