# Calibration, linearization & compensation

A sensor's raw output is rarely the final answer. **Calibration** corrects for
its imperfections, **linearization** straightens its curve, and **compensation**
removes the influence of unwanted variables - chiefly temperature.

## Linearization: straightening the curve

Most sensors are nonlinear (the NTC thermistor from the Basics course is a prime
example). Two practical approaches:

- **Polynomial fit** - fit $y = a_0 + a_1 x + a_2 x^2 + \dots$ to calibration data
  and evaluate it in software.
- **Lookup table (LUT) + interpolation** - store measured points and linearly
  interpolate between them. Cheap, fast, and handles any shape.

A cubic polynomial corrects a curved sensor back onto the ideal straight line:

```plot
{"title": "Polynomial linearization corrects a curved sensor", "xLabel": "true input", "yLabel": "reading", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "10*sqrt(x/10)", "label": "raw (curved) reading", "color": "#dc2626"}, {"expr": "x", "label": "after linearization", "color": "#16a34a"}]}
```

## Compensation: temperature is everyone's enemy

Almost every sensor drifts with temperature. Two parameters drift:

- **Offset/zero drift** - the output at zero input wanders with $T$.
- **Span/sensitivity drift** - the slope changes with $T$.

You compensate by measuring the temperature too (an on-chip sensor) and applying a
correction: $y_{corr} = (y_{raw} - \text{offset}(T)) / \text{gain}(T)$. Without it,
a pressure sensor calibrated at 25 C reads wrong on a cold morning. Slide the
temperature and watch an uncompensated zero drift away:

```plot
{"title": "Uncompensated offset drift vs temperature (slide temp coefficient)", "xLabel": "temperature (degC)", "yLabel": "zero-offset error (mV)", "xRange": [-20, 80], "yRange": [-30, 30], "grid": true, "controls": [{"name": "tc", "range": [0.1, 0.6], "value": 0.3, "label": "drift coefficient (mV/degC)"}], "functions": [{"expr": "tc*(x - 25)", "label": "offset error vs T"}]}
```

## Multi-point calibration

A single gain/offset (two-point) calibration only fixes a straight line. For a
curved sensor, calibrate at **many** points across the range and fit, or build the
LUT. The residual after fitting is your **calibration uncertainty**.

```mermaid
flowchart LR
  RAW["raw reading"] --> LIN["linearize (poly / LUT)"]
  TEMP["temperature"] --> COMP["temperature compensation"]
  LIN --> COMP
  COMP --> OUT["calibrated value"]
```

```matlab
% Cubic linearization from calibration data (xcal, ycal)
p = polyfit(ycal, xcal, 3);       % fit input as fn of raw output
x_est = polyval(p, y_raw);        % linearized estimate
```

```python
import numpy as np
p = np.polyfit(ycal, xcal, 3)     # fit input as fn of raw output
x_est = np.polyval(p, y_raw)      # linearized estimate
```

> **Practical insight:** calibrate over the **full operating range and
> temperature**, not just at room temperature - the errors you didn't measure are
> the ones that bite in the field. Re-calibrate periodically; sensors age.

**Next:** pulling tiny signals out of the noise - precision techniques.
