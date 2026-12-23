# State-space representation (A, B, C, D)

A linear time-invariant (LTI) system in **state-space form** is

$$\dot{\mathbf{x}} = A\,\mathbf{x} + B\,\mathbf{u}, \qquad
  \mathbf{y} = C\,\mathbf{x} + D\,\mathbf{u}.$$

- $\mathbf{x} \in \mathbb{R}^n$ — the **state** vector (what the system
  remembers).
- $\mathbf{u} \in \mathbb{R}^m$ — the **input** (control) vector.
- $\mathbf{y} \in \mathbb{R}^p$ — the measured **output** vector.
- $A$ ($n\times n$) is the **system matrix** (internal dynamics), $B$ the
  **input matrix**, $C$ the **output matrix**, $D$ the **feedthrough** (often
  $0$).

## Worked example: mass–spring–damper

For $m\ddot{q} + c\dot{q} + k q = u$, choose states position and velocity,
$\mathbf{x} = \begin{bmatrix} q \\ \dot q \end{bmatrix}$:

$$A = \begin{bmatrix} 0 & 1 \\ -\tfrac{k}{m} & -\tfrac{c}{m} \end{bmatrix},\;
  B = \begin{bmatrix} 0 \\ \tfrac{1}{m} \end{bmatrix},\;
  C = \begin{bmatrix} 1 & 0 \end{bmatrix},\; D = 0.$$

```mermaid
flowchart LR
  U[input u] --> B((B))
  B --> SUM(("+"))
  SUM --> INT["integrator 1/s -> x"]
  INT --> C((C))
  C --> Y[output y]
  INT --> A((A))
  A --> SUM
```

The same plant has **many** valid state representations (any invertible change of
coordinates $\mathbf{z} = T\mathbf{x}$ gives another), but the input/output
behaviour is identical. The choice of states is yours; pick ones that are
physically meaningful or numerically convenient.

**Next:** solving the state equation in time.
