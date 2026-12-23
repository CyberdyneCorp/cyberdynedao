# Optimal estimation & LQG (the Kalman filter)

The Luenberger observer assumed clean measurements. Reality has **process noise**
(unmodelled disturbances) and **measurement noise** (sensor error). The
**Kalman filter** is the *optimal* observer for a linear system with Gaussian
noise — it is a Luenberger observer whose gain is chosen to **minimise the
estimation-error variance**.

For the model
$\dot{\mathbf{x}} = A\mathbf{x} + B\mathbf{u} + \mathbf{w}$,
$\mathbf{y} = C\mathbf{x} + \mathbf{v}$ with covariances $W$ (process) and $V$
(measurement), it runs two repeating steps:

- **Predict** — push the estimate and its covariance forward through the model.
- **Update** — correct with the new measurement, weighted by the **Kalman gain**
  $L = PC^\top V^{-1}$, which balances trust in the model against trust in the
  sensor ($P$ solves a Riccati equation — the **dual** of the LQR's).

Heavy sensor noise ⟹ small gain (lean on the model); precise sensor ⟹ large gain
(lean on the measurement). The filter blends a noisy measurement and a model
prediction into an estimate **better than either** alone:

```plot
{"title": "Kalman filter: estimate tracks truth, smoothing noisy data", "xLabel": "time t", "yLabel": "state / measurement", "xRange": [0, 12], "yRange": [-1.5, 1.5], "functions": [{"expr": "sin(x)", "label": "true state (unknown)", "color": "#16a34a"}, {"expr": "sin(x) + 0.35*sin(11*x)", "label": "noisy measurement y", "color": "#94a3b8"}, {"expr": "sin(x) + 0.05*sin(11*x)", "label": "Kalman estimate x-hat", "color": "#2563eb"}]}
```

## LQG: putting it together

The **Linear Quadratic Gaussian** controller is the headline result of optimal
control: **LQR feedback + Kalman filter**. By the **separation principle**, design
the optimal regulator $K$ and the optimal estimator $L$ **independently**, then
feed the controller the filter's estimate, $\mathbf{u} = -K\hat{\mathbf{x}}$ —
provably optimal for the noisy linear-Gaussian problem.

```mermaid
flowchart LR
  R[reference] --> SUM(("+"))
  SUM -- u --> P["plant (+ process noise w)"]
  P -- "y + noise v" --> KF["Kalman filter -> x-hat"]
  KF -- "x-hat" --> K["-K (LQR gain)"]
  K --> SUM
```

**Next:** put the whole track to work — a design case study.
