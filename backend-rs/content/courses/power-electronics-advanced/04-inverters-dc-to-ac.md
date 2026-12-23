# Inverters: DC to AC

An **inverter** synthesizes AC from DC - the conversion behind solar systems,
UPSs, EV traction, and every variable-speed motor drive. The core is a
**bridge** of switches that connects the load to +DC or -DC; the trick is
choosing the switching pattern so the *average* traces a sine.

## Sinusoidal PWM (SPWM)

Compare a low-frequency **sine reference** with a high-frequency **triangle
carrier**: switch high when the sine is above the carrier, low when below. The
result is a PWM whose duty varies sinusoidally, so its filtered average is a
clean sine:

```plot
{"title": "Sinusoidal PWM: sine reference vs triangle carrier", "xLabel": "time", "yLabel": "normalized", "xRange": [0, 3.1416], "yRange": [-1.2, 1.2], "grid": true, "functions": [{"expr": "0.8*sin(2*x)", "label": "sine reference", "color": "#dc2626"}, {"expr": "4*abs(mod(x*4, 1) - 0.5) - 1", "label": "triangle carrier", "color": "#2563eb"}]}
```

Where the red sine is above the blue triangle, the output is high; the wider
high-pulses near the sine peak give a higher local average. An LC filter (or the
motor's own inductance) recovers the sine.

The **modulation index** $m_a$ (sine amplitude / carrier amplitude) sets the
output amplitude; pushing $m_a > 1$ (**overmodulation**) gains amplitude at the
cost of low-order harmonics.

## Single- vs three-phase

```mermaid
flowchart LR
  DC["DC bus"] --> INV["3-phase bridge (6 switches)"]
  CTRL["SPWM control"] --> INV
  INV --> MOTOR["3-phase AC (motor / grid)"]
```

A **three-phase** inverter (six switches, three half-bridges) produces three
sine waves 120 degrees apart - the standard for motors and grid-tie. Higher
carrier frequency = cleaner output but more switching loss; real drives often use
**space-vector PWM** (a smarter pattern) for better DC-bus use and lower
harmonics.

```matlab
Vdc = 400; ma = 0.9;
Vphase_pk = ma*Vdc/2;          % peak phase voltage (SPWM, linear range)
```

```python
Vdc, ma = 400, 0.9
Vphase_pk = ma*Vdc/2           # peak phase voltage (SPWM, linear range)
```

> **Practical insight:** SPWM (or SVPWM) turns a DC bus into adjustable-amplitude,
> adjustable-frequency AC - which is exactly what a motor drive needs. Push the
> carrier up for audio-quiet, clean output; watch the switching loss.

**Next:** the biggest application - motor drives.
