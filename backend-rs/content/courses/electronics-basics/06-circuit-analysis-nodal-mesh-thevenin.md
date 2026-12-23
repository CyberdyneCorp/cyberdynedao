# Circuit analysis: nodal, mesh & Thevenin

For anything bigger than one loop, use a systematic method that turns the
circuit into **linear equations** $G\mathbf{v} = \mathbf{i}$.

## Nodal analysis (the computer's favourite)

1. Pick a **ground** (reference) node.
2. Write **KCL** at every other node, expressing branch currents via Ohm's law.
3. Solve the linear system for the node voltages.

This is exactly how **SPICE** simulators work, and what you'll code in the lab.

## Mesh analysis

The dual: assign a **loop current** to each independent loop, write **KVL**
around each, and solve. Nodal is usually easier when there are fewer nodes;
mesh when there are fewer loops.

## Thevenin & Norton: shrink any network to a two-terminal box

Any linear network, seen from two terminals, behaves like **one source plus one
resistor**:

- **Thevenin:** a voltage source $V_{th}$ in series with $R_{th}$.
- **Norton:** a current source $I_N$ in parallel with $R_N$ (with $R_N = R_{th}$).

$V_{th}$ is the open-circuit voltage; $R_{th}$ is the resistance looking in with
sources zeroed. This is how engineers reason about *output impedance* and
*loading* without re-solving the whole circuit each time.

```mermaid
flowchart LR
  BOX["any linear network"] --> EQ["Vth in series with Rth"]
  EQ --> LOAD["load"]
```

```matlab
% Nodal analysis: G * v = i  (two unknown nodes)
G = [1/R1 + 1/R2 + 1/R4, -1/R2;
     -1/R2,               1/R2 + 1/R3];
i = [Vs/R1; 0];
v = G \ i;                 % node voltages
```

```python
import numpy as np
G = np.array([[1/R1 + 1/R2 + 1/R4, -1/R2],
              [-1/R2,               1/R2 + 1/R3]])
i = np.array([Vs/R1, 0.0])
v = np.linalg.solve(G, i)   # node voltages
```

**Next:** power and energy - and getting the most of it.
