# Transformers in power systems

The grid only works because we can change voltage almost losslessly, and the
device that does it is the **transformer**. Two coils share a magnetic core; the
**turns ratio** sets the voltage ratio:

$$\frac{V_1}{V_2} = \frac{N_1}{N_2} = a, \qquad
\frac{I_1}{I_2} = \frac{N_2}{N_1} = \frac{1}{a}.$$

Volts trade for amps: step the voltage **up** by $a$ and the current steps
**down** by $a$, so the power $S = VI$ is (nearly) conserved. Slide the turns
ratio:

```plot
{"title": "Transformer: secondary voltage vs turns ratio (primary 11 kV)", "xLabel": "primary voltage (kV)", "yLabel": "secondary voltage (kV)", "xRange": [1, 25], "yRange": [0, 30], "grid": true, "controls": [{"name": "a", "range": [0.2, 5], "value": 0.5, "label": "turns ratio a = N1/N2"}], "functions": [{"expr": "x/a", "label": "V2 = V1 / a"}]}
```

## Tap changers - fine voltage control

The turns ratio is not always fixed. A transformer's winding has **taps** -
extra connection points that change the effective turns by a few percent. An
**on-load tap changer** (OLTC) adjusts taps automatically while energized to hold
the downstream voltage steady as load varies through the day. Slide the tap and
watch the regulated voltage shift:

```plot
{"title": "Tap changer trims the output voltage (nominal 11 kV)", "xLabel": "tap position", "yLabel": "output voltage (kV)", "xRange": [-8, 8], "yRange": [9.5, 12.5], "grid": true, "controls": [{"name": "step", "range": [0.5, 2.5], "value": 1.25, "label": "percent per tap step"}], "functions": [{"expr": "11*(1 + step*x/100)", "label": "regulated V"}]}
```

## Three-phase connections

Three single-phase transformers (or one three-phase unit) connect as **wye-wye,
delta-delta, wye-delta, or delta-wye**. The choice matters:

- **Delta-wye** is the workhorse step-down: the wye secondary provides a neutral
  for distribution, while the delta primary traps harmonic currents.
- A delta-wye introduces a fixed **30-degree phase shift** that protection and
  paralleling schemes must account for.

```mermaid
flowchart LR
  HV["delta primary (HV)"] --> CORE["magnetic core"]
  CORE --> LV["wye secondary (LV + neutral)"]
```

## Real-world example

A distribution substation transformer might be 138 kV delta to 13.8 kV wye, 30
MVA, with an OLTC nudging taps every few minutes so neighborhood voltage stays
near 1.0 pu from quiet 3 a.m. to the evening cooking peak. Losses are tiny: large
power transformers exceed 99% efficiency, which is why high-voltage transmission
is even worth the trouble.

```matlab
N1 = 1000; N2 = 100; a = N1/N2;    % 10:1 step-down
V1 = 11e3; V2 = V1/a;              % 1100 V
I2 = 50; I1 = I2/a;                % primary current
```

```python
N1 = 1000; N2 = 100; a = N1/N2     # 10:1 step-down
V1 = 11e3; V2 = V1/a               # 1100 V
I2 = 50; I1 = I2/a                 # primary current
```

**Next:** put AC power to work - plot the power triangle and three-phase waves.
