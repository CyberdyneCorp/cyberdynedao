\
# Two-port networks

Amplifiers, filters and transmission lines are often treated as black boxes with
an **input port** and an **output port**. A **two-port network** characterises the
box purely by how its two port voltages and currents relate — no need to know the
internal topology.

Several equivalent parameter sets exist, each convenient for different work:

- **z-parameters** (impedance): $\mathbf{V} = \mathbf{z}\,\mathbf{I}$ — open-circuit
  tests.
- **y-parameters** (admittance): $\mathbf{I} = \mathbf{y}\,\mathbf{V}$ —
  short-circuit tests.
- **h-parameters** (hybrid): mix voltage and current — the classic for transistor
  models ($h_{fe}$ is the current gain $\beta$).
- **ABCD (transmission) parameters:** relate input to output as
  $\begin{bmatrix}V_1\\I_1\end{bmatrix} = \begin{bmatrix}A & B\\C & D\end{bmatrix}\begin{bmatrix}V_2\\-I_2\end{bmatrix}$.

The ABCD form has a superpower: **cascading** two-ports (output of one into the
input of the next) is just **matrix multiplication** of their ABCD matrices —
ideal for chained stages and transmission lines.

```mermaid
flowchart LR
  IN["Port 1: V1, I1"] --> N1["Two-port A (matrix M₁)"]
  N1 --> N2["Two-port B (matrix M₂)"]
  N2 --> OUT["Port 2: V2, I2 (overall = M₁·M₂)"]
```

Any one set converts to any other by algebra, so you measure in whatever way is
easiest and convert as needed.

**Next:** the magnetically coupled two-port — the transformer.
