# PLL dynamics: bandwidth, stability & lock time

A PLL is a control loop, so it has a **loop bandwidth** and a **damping factor**.
A second-order loop behaves like the canonical system

$$H(s) = \frac{2\zeta\omega_n s + \omega_n^2}{s^2 + 2\zeta\omega_n s + \omega_n^2},$$

with natural frequency $\omega_n$ and damping $\zeta$. The loop's step response to
a phase/frequency disturbance shows the trade directly — too little damping rings
and overshoots, too much is sluggish:

```plot
{"title": "PLL lock transient: damping shapes the settling", "xLabel": "time (1/wn)", "yLabel": "phase error -> 0", "xRange": [0, 12], "yRange": [-0.5, 1.4], "functions": [{"expr": "exp(-0.3*x)*cos(x)", "label": "underdamped (zeta=0.3): rings", "color": "#dc2626"}, {"expr": "exp(-0.707*x)*cos(0.707*x)", "label": "zeta=0.707: fast, minimal overshoot", "color": "#2563eb"}, {"expr": "exp(-1.5*x)", "label": "overdamped: slow", "color": "#94a3b8"}]}
```

Design tensions:

- **Loop bandwidth** — wide locks fast and tracks the reference (cleaning VCO
  noise) but lets through more reference noise and spurs; narrow does the reverse.
- **Stability** — set by the loop-filter zero; $\zeta \approx 0.707$ is the usual
  sweet spot for fast, low-overshoot locking.
- **Lock time** — roughly several $1/\omega_n$; tighter frequency tolerance and
  larger frequency jumps lengthen it.

A useful rule: the PLL **high-pass filters** VCO noise and **low-pass filters**
reference noise, so the loop bandwidth is chosen where those two cross to minimise
total output jitter.

**Next:** the noise that the loop is fighting — jitter & phase noise.
