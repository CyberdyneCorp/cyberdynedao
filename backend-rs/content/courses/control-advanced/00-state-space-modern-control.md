# State-space & modern control

Classic control lives in one input, one output, and the frequency domain.
**Modern control** (Kalman, 1960) works directly in the time domain with the
system's internal **state** $\mathbf{x}$ - a vector of the variables that
summarise its past (positions, velocities, currents, ...):

$$\dot{\mathbf{x}} = A\mathbf{x} + B\mathbf{u}, \qquad \mathbf{y} = C\mathbf{x} + D\mathbf{u}.$$

$A$ is the system dynamics, $B$ how inputs enter, $C$ what you measure. This
scales naturally to **MIMO** (many inputs/outputs) where transfer-function
algebra gets unwieldy.

```mermaid
flowchart LR
  U["u"] --> B["B"]
  B --> SUM(("sum"))
  SUM --> INT["integrate -> x"]
  INT --> C2["C"]
  C2 --> Y["y"]
  INT --> A2["A"]
  A2 --> SUM
```

## Two questions modern control asks first

- **Controllability** - can the inputs actually steer every state? (Check the
  rank of $[B\;AB\;A^2B\;\dots]$.)
- **Observability** - can you reconstruct every state from the outputs? (Rank of
  the observability matrix.)

If a mode is uncontrollable you can't move it; if unobservable you can't see it.
Both have to hold for full state feedback and estimation to work.

```matlab
sys = ss(A, B, C, D);
rank(ctrb(sys))             % = n  -> controllable
rank(obsv(sys))             % = n  -> observable
```

```python
import numpy as np
n = A.shape[0]
Cc = np.hstack([np.linalg.matrix_power(A, i) @ B for i in range(n)])
controllable = np.linalg.matrix_rank(Cc) == n
```

> **Practical insight:** state-space shines for MIMO, time-varying, and optimal
> control, and it's the language of estimation (Kalman) and MPC. For a clean
> SISO loop, classic PID is often simpler and just as good - pick the tool, not
> the fashion.

**Next:** designing the feedback - pole placement and LQR.
