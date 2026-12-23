\
# Intro to random processes

A **random (stochastic) process** $X(t)$ is a family of random variables indexed
by time. Fix the time $t$ and $X(t)$ is an ordinary RV; fix the outcome
$\omega$ (one run of the experiment) and $X(t, \omega)$ is a deterministic
**realization** or **sample path**. The collection of all sample paths is the
**ensemble**.

```mermaid
flowchart LR
  W["Random experiment outcome ω"] --> P["Stochastic process X(t, ω)"]
  P --> R1["Realization 1: sample path x1(t)"]
  P --> R2["Realization 2: sample path x2(t)"]
  P --> R3["Realization 3: sample path x3(t)"]
  R1 --> E["Ensemble = all sample paths"]
  R2 --> E
  R3 --> E
```

Two ways to average:
- **Ensemble average** — average across many sample paths *at a fixed time* $t$:
  the mean $m_X(t) = E[X(t)]$.
- **Time average** — average one sample path *over time*.

When the two agree, the process is **ergodic** (Intermediate track). The
first-order description is the time-varying mean and variance; the deeper
structure lives in how $X(t_1)$ and $X(t_2)$ relate — the **autocorrelation**.

Below: three example sample paths (here, sinusoids with random phase) drawn from
one ensemble:

```plot
{"title": "Three realizations of a random process", "xLabel": "time t", "yLabel": "x(t)", "xRange": [0, 12], "yRange": [-1.5, 1.5], "functions": [{"expr": "sin(x)", "label": "x1(t)", "color": "#2563eb"}, {"expr": "sin(x + 1.0)", "label": "x2(t)", "color": "#dc2626"}, {"expr": "sin(x + 2.2)", "label": "x3(t)", "color": "#16a34a"}]}
```

**Next course:** stationarity makes these averages independent of *when* you
look, unlocking the spectral tools.
