# Model predictive control (MPC)

**Model predictive control** is the dominant advanced method in industry because
it does one thing the others cannot: it handles **constraints** — actuator
limits, state bounds, safety envelopes — directly and optimally.

At every sampling instant MPC:

1. uses the model to **predict** the output over a horizon of $N$ steps for a
   candidate sequence of future inputs;
2. solves a constrained **optimisation** for the input sequence that minimises a
   cost (tracking error + effort) subject to $u_{\min} \le u \le u_{\max}$ and
   state limits;
3. applies **only the first** input of that optimal sequence;
4. shifts the window forward and **repeats** at the next step.

That step-4 re-solving is the **receding horizon** — it turns an open-loop optimal
plan into closed-loop feedback and absorbs disturbances and model error.

```mermaid
flowchart LR
  R[reference trajectory] --> OPT["optimizer: min cost over N steps s.t. constraints"]
  X["current state x_k (or estimate)"] --> OPT
  MOD["prediction model"] --> OPT
  OPT -- "u*_k ... u*_(k+N-1)" --> APPLY["apply first input u*_k only"]
  APPLY -- u_k --> P["plant"]
  P -- "x_(k+1)" --> X
  APPLY -. "shift window, re-solve" .-> OPT
```

The cost over the prediction window typically looks like

$$J = \sum_{i=0}^{N-1}\Big( \|\,y_{k+i} - r_{k+i}\,\|_Q^2
  + \|\,u_{k+i}\,\|_R^2 \Big),$$

so unconstrained MPC reduces to LQR — MPC is "LQR that can say *no* to limits".
Below, a predicted output ramping to a setpoint while respecting a hard ceiling
the controller must not cross:

```plot
{"title": "MPC prediction: track the reference but honour a hard limit", "xLabel": "prediction step (time)", "yLabel": "output y", "xRange": [0, 10], "yRange": [0, 1.3], "functions": [{"expr": "1 - exp(-0.8*x)", "label": "predicted output y", "color": "#2563eb"}, {"expr": "1.1 + 0*x", "label": "hard upper limit", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "setpoint r = 1", "color": "#16a34a", "size": 5}]}
```

The price is **online computation** — each step solves an optimisation — which is
why MPC rose with cheap fast processors.

**Next:** designing for what we *don't* know — robust control.
