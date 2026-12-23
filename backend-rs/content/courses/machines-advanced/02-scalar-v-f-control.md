# Scalar V/f control

The simplest way to run an induction motor at variable speed is **scalar
volts-per-hertz (V/f) control**: change the supply **frequency** to set the speed,
and change the **voltage** in proportion to keep the magnetic flux constant.

## Why voltage must track frequency

Stator flux is roughly $\Phi \propto V/f$ (from Faraday). If you lower frequency
to slow the motor but keep voltage up, flux soars and the iron **saturates**,
drawing huge magnetizing current. So you hold $V/f$ constant - a straight line
through the origin - up to **base speed**, then keep voltage at its maximum and
raise only frequency (the **field-weakening / constant-power** region):

```plot
{"title": "V/f profile: constant V/f to base speed, then field weakening (slide boost)", "xLabel": "frequency (Hz)", "yLabel": "voltage (V)", "xRange": [0, 80], "yRange": [0, 420], "grid": true, "controls": [{"name": "boost", "range": [0, 40], "value": 15, "label": "low-speed voltage boost (V)"}], "functions": [{"expr": "min(400, boost + (400 - boost)*x/50)", "label": "stator voltage", "color": "#2563eb"}]}
```

## Low-speed boost

At very low frequency the stator resistance drop becomes significant and flux
collapses, so practical V/f adds a small **voltage boost** (the intercept above) to
keep low-speed torque.

```mermaid
flowchart LR
  REF["speed reference"] --> FREQ["set frequency f"]
  FREQ --> VF["V = (V/f) * f + boost"]
  VF --> PWM["PWM"] --> INV["inverter"] --> M["induction motor"]
```

## Where V/f wins and where it loses

| Aspect | V/f (scalar) | FOC (vector) |
|--------|--------------|--------------|
| Position sensor | not needed | needed (or estimated) |
| Dynamic response | slow | fast, precise |
| Torque at zero speed | poor | excellent |
| Compute cost | tiny | needs a DSP/MCU |
| Typical use | fans, pumps, HVAC | EV, robotics, servos |

V/f is **open-loop** on torque - perfect for **pumps and fans**, where slowing the
motor 20% cuts power ~50% (the cube law of fan/pump loads), saving enormous energy
versus throttling a valve. For dynamic, precise torque you need vector control.

```matlab
f = 30; Vrated = 400; frated = 50; boost = 15;
V = boost + (Vrated - boost)*f/frated;    % V/f with boost
V = min(V, Vrated);                       % clamp above base speed
```

```python
f, Vrated, frated, boost = 30, 400, 50, 15
V = boost + (Vrated - boost)*f/frated     # V/f with boost
V = min(V, Vrated)                        # clamp above base speed
```

> **Real-world insight:** retrofitting fixed-speed HVAC fans and pumps with V/f
> variable-frequency drives is one of the highest-return energy-efficiency moves
> in any building - often paying for itself in under two years.

**Next:** controlling torque directly - field-oriented control.
