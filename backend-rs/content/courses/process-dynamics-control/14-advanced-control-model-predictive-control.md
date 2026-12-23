# Advanced control (model predictive control)

PID controls one loop at a time. But real units are **multivariable** -
moving one valve shifts several variables at once (a distillation column's
reflux affects both top and bottom composition), and there are **constraints**
(valve limits, purity specs, safety limits). **Model Predictive Control
(MPC)** is the standard **advanced process control (APC)** answer, deployed
on thousands of refinery and chemical units.

MPC uses an explicit **dynamic model** of the process to **predict** the
future response over a **prediction horizon**, then solves an **optimization**
at every control step to choose the moves that best track the targets while
**respecting constraints**:

```text
At each step, MPC solves (conceptually):

  minimize   sum over future k of  ( y_predicted(k) - setpoint )^2
             +  weight * ( change in u(k) )^2

  subject to:   u_min   <=  u(k)  <=  u_max     (valve limits)
                y_min   <=  y(k)  <=  y_max     (quality/safety limits)

Apply only the FIRST computed move, then measure and re-solve
next step - this is the "receding horizon" idea.
```

The **receding horizon**: compute an optimal sequence of moves, apply only
the first, then measure and re-optimise - so MPC constantly corrects for
model error and new disturbances, like feedback wrapped around prediction.

Why plants pay for MPC:

- **Handles interaction** - one controller coordinates many inputs and
  outputs together instead of fighting single loops.
- **Respects constraints explicitly** - it can push the process *right up
  against* a limit safely, which is where the money is (operate closer to
  the maximum-throughput or minimum-energy constraint).
- **Anticipates** - because it predicts, it starts acting before a modelled
  disturbance fully arrives.

The cost is a **good dynamic model** (identified from **step tests** or
plant data) and ongoing maintenance - models drift as equipment ages.

```mermaid
graph TD
    MODEL["Dynamic process model"] --> PRED["Predict future outputs"]
    MEAS["Current measurements"] --> PRED
    PRED --> OPT["Optimize moves over horizon"]
    CONS["Constraints valve and quality limits"] --> OPT
    OPT --> MOVE["Apply first move only"]
    MOVE --> MEAS
```

Remember: MPC predicts with a model, optimizes the moves over a horizon
subject to constraints, applies the first move, and re-solves each step -
letting a plant run closer to its limits than single-loop PID safely can.
