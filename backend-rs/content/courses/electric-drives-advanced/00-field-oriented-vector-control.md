# Field-oriented (vector) control

**Field-oriented control (FOC)** makes an AC motor behave like the easy DC motor:
it lets you control torque and flux *independently*. The trick is a change of
reference frame.

The three stator currents are transformed into a frame **rotating with the
rotor** (the **dq frame**) via Clarke ($abc\to\alpha\beta$) and Park
($\alpha\beta\to dq$) transforms. In that frame the AC quantities become DC:

- **$i_d$** — the **flux-producing** current (aligned with the rotor field).
- **$i_q$** — the **torque-producing** current (90° ahead).

Torque becomes the clean, DC-like law $\tau = \frac{3}{2}\,\frac{p}{2}\,
\lambda_{pm}\, i_q$. For a surface PMSM you simply set $i_d = 0$ and command
torque through $i_q$.

```mermaid
flowchart LR
    WREF["ω*"] --> SPI[Speed PI] --> IQ["i_q*"]
    ID["i_d* = 0"] --> CPI
    IQ --> CPI[dq current PI]
    CPI -- "v_d, v_q" --> IPARK[Inverse Park] --> SVPWM[SVPWM] --> INV[Inverter] --> M[Motor]
    M -- i_abc --> CLARKE[Clarke + Park] --> CPI
    M -- θ --> CLARKE & IPARK
```

Because the controlled quantities are DC, simple PI regulators give zero
steady-state error and a fast, well-damped torque response:

```plot
{"title": "FOC torque step: i_q tracks its command in milliseconds", "xLabel": "time (ms)", "yLabel": "torque-producing current i_q (per-unit)", "xRange": [0, 8], "yRange": [0, 1.2], "functions": [{"expr": "1 - exp(-1.4*x)", "label": "i_q response", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "i_q* command", "color": "#dc2626", "size": 6}]}
```

FOC needs accurate **rotor angle** $\theta$ (encoder/resolver, or estimated) and
real-time computation, but it delivers the smooth, high-bandwidth torque control
that servos, robotics and EV traction demand.

**Next:** the modulation that realises the FOC voltage command — SVPWM.
