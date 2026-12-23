# PWM & the voltage-source inverter

A **voltage-source inverter (VSI)** uses six switches (three legs, two switches
each) to connect each motor phase to either the top or bottom of the DC link.
Switching alone gives only full-on or full-off — so we use **pulse-width
modulation (PWM)** to control the *average*.

```mermaid
flowchart TB
    DCp["+ DC link"] --> Sa1 & Sb1 & Sc1
    Sa1 --> A((A)) --> Sa2
    Sb1 --> B((B)) --> Sb2
    Sc1 --> C((C)) --> Sc2
    Sa2 & Sb2 & Sc2 --> DCn["− DC link"]
    A & B & C --> MOT[Motor windings]
```

In **sine-triangle PWM** a low-frequency sinusoidal *reference* is compared to a
high-frequency *triangular carrier*. When the sine is above the carrier the top
switch is on; otherwise the bottom is. The **duty cycle** therefore tracks the
sine, so the *average* phase voltage is sinusoidal even though the instantaneous
voltage is a train of pulses:

```plot
{"title": "PWM: average (sine) emerges from a switched pulse train", "xLabel": "phase angle (rad)", "yLabel": "voltage (per-unit)", "xRange": [0, 6.283], "yRange": [-1.2, 1.2], "functions": [{"expr": "0.9*sin(x)", "label": "reference / average", "color": "#dc2626"}, {"expr": "0.9*sin(x) + 0.12*sin(21*x)", "label": "switched output (approx)", "color": "#2563eb"}]}
```

Key parameters:

- **Switching frequency** $f_{sw}$ — higher gives smoother current and quieter
  operation, but more switching loss.
- **Modulation index** $m$ — the reference amplitude relative to the carrier;
  it sets the output voltage magnitude (linear up to $m=1$).

A **dead-time** delay between turning one switch off and its partner on prevents
shoot-through (both switches in a leg conducting and shorting the DC link).

**Next:** the simplest way to run an induction motor at variable speed — V/f.
