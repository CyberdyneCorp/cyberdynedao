# Model Predictive Control (MPC)

PID and LQR react to the present. **MPC** looks **ahead**: at every step it uses
a model to predict the next $N$ outputs, solves an **optimization** for the best
sequence of moves over that horizon, applies only the **first** move, then
repeats next step with fresh measurements. This is **receding-horizon** control.

```mermaid
flowchart LR
  M["measure state"] --> OPT["optimize u over horizon N (respecting constraints)"]
  OPT --> APPLY["apply only u(0)"]
  APPLY --> WAIT["wait one step"]
  WAIT --> M
```

It minimises a cost over the horizon - tracking error plus control effort -

$$\min_{u_0,\dots,u_{N-1}} \sum_{i=1}^{N} \lVert y_i - r \rVert_Q^2 + \sum_{i=0}^{N-1}\lVert u_i \rVert_R^2,$$

**subject to constraints**: $u_{min} \le u \le u_{max}$, slew limits, output
bounds. That constraint handling is MPC's superpower.

## Why industry loves MPC

- **Constraints, natively.** It keeps valves, currents, and temperatures inside
  hard limits while staying optimal - PID only fakes this with clamps.
- **MIMO and coupling.** One optimizer coordinates many actuators that interact.
- **Preview.** If you know the reference or a disturbance is coming (a batch
  recipe, road ahead), MPC acts *before* the error appears.

The price: you solve an optimization **every sample**, so you need a decent model
and compute budget. It started in 1970s refineries (slow processes, big payoff)
and now runs on chips fast enough for drones and engines.

```matlab
mpcobj = mpc(plant, Ts, p, m);     % prediction p, control horizon m
mpcobj.MV.Min = -25; mpcobj.MV.Max = 25;   % input constraints
```

```python
# Each step: build the prediction, solve a QP (cvxpy/OSQP in a full env),
# apply u[0], then re-measure and repeat (receding horizon).
```

> **Practical insight:** horizon length and the move-cost $R$ are your main
> dials; longer horizons are smoother but cost more compute. Always include a
> feasibility fallback - a real plant will violate a constraint eventually.

**Next:** rejecting whatever you didn't model - ADRC.
