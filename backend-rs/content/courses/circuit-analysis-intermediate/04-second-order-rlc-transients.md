\
# Second-order RLC transients

Put a resistor, inductor **and** capacitor together and you get a **second-order**
circuit, governed by a second-order differential equation. Its character is set
by the **damping ratio** $\zeta$, comparing dissipation to the natural
oscillation $\omega_0 = 1/\sqrt{LC}$.

Three regimes:

- **Overdamped** ($\zeta > 1$): two real roots, a slow non-oscillatory crawl to
  the final value.
- **Critically damped** ($\zeta = 1$): the fastest approach with **no** overshoot.
- **Underdamped** ($\zeta < 1$): complex roots — the response **rings**,
  oscillating at the damped frequency $\omega_d = \omega_0\sqrt{1-\zeta^2}$ while
  decaying.

Compare a smooth (near-critical) approach with a ringing underdamped step
response settling to the same final value of 1:

```plot
{"title": "RLC step: critically damped vs underdamped (ringing)", "xLabel": "t (s)", "yLabel": "output", "xRange": [0, 12], "yRange": [0, 1.8], "functions": [{"expr": "1 - (1 + x)*exp(-x)", "label": "critically damped (no overshoot)", "color": "#2563eb"}, {"expr": "1 - exp(-0.4*x)*cos(2*x)", "label": "underdamped (rings, ζ < 1)", "color": "#dc2626"}]}
```

The underdamped curve overshoots and oscillates before settling; the critically
damped one is the fastest response that never overshoots. Designers trade
**speed against overshoot** — fast logic and control loops are tuned just shy of
critical damping.

**Next:** steady sinusoids — AC analysis with phasors.
