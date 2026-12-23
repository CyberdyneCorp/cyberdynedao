# Sensors & transducers overview

A **sensor** turns a physical quantity (temperature, force, light, motion) into
an electrical signal you can measure. A **transducer** is the broader term for
any device that converts one form of energy to another - every sensor is a
transducer. This is the front door of every measurement system, from a kitchen
thermostat to the Mars rover.

## The transfer function

The heart of any sensor is its **transfer function**: the relationship between
the physical input $x$ and the electrical output $y$. The ideal is linear:

$$y = S\,x + b,$$

where $S$ is the **sensitivity** (output per unit input, e.g. mV per degree C)
and $b$ is the offset. The steeper the line, the more sensitive the sensor.
Slide the sensitivity and watch the line tilt:

```plot
{"title": "Sensor transfer function: y = S x + offset (slide sensitivity)", "xLabel": "physical input x", "yLabel": "electrical output y", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "controls": [{"name": "S", "range": [0.2, 2], "value": 1, "label": "sensitivity S"}], "functions": [{"expr": "S*x + 1", "label": "y = S x + offset"}]}
```

## The key specifications

| Spec | Meaning | Why it matters |
|------|---------|----------------|
| **Sensitivity** | output per unit input ($dy/dx$) | small signals need high $S$ |
| **Range / span** | min-to-max measurable input | don't exceed it |
| **Linearity** | how straight the real curve is | nonlinearity = error |
| **Resolution** | smallest detectable change | sets the finest reading |
| **Hysteresis** | output depends on history/direction | repeatability error |

## Real nonlinearity

No real sensor is perfectly straight. A thermistor's resistance, for example, is
strongly nonlinear with temperature. Here the ideal line and a realistic curved
response diverge at the ends - the gap is the **nonlinearity error**:

```plot
{"title": "Ideal linear vs real nonlinear sensor response", "xLabel": "input", "yLabel": "output", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "ideal linear", "color": "#2563eb"}, {"expr": "x + 0.06*(x-5)^2 - 1.5", "label": "real (nonlinear)", "color": "#dc2626"}]}
```

## Common sensor types in the wild

- **Temperature** - thermocouple (industrial furnaces), RTD (precision labs),
  thermistor (cheap consumer thermostats).
- **Force/pressure** - strain-gauge load cells (bathroom scales, truck weigh
  stations), piezoresistive pressure sensors (car tire monitors).
- **Motion** - MEMS accelerometers and gyros (phones, drones, airbags).
- **Light** - photodiodes (cameras), photoresistors (night lights).

```matlab
S = 0.01;  offset = 0.5;          % 10 mV/degC, 0.5 V offset
T = 25;                           % temperature in degC
Vout = S*T + offset;              % 0.75 V
```

```python
S, offset = 0.01, 0.5             # 10 mV/degC, 0.5 V offset
T = 25                            # degC
Vout = S*T + offset               # 0.75 V
```

> **Practical insight:** always check the **range** first - a sensor measuring
> outside its span saturates or breaks, and the numbers it returns are garbage.

**Next:** the raw sensor signal is rarely usable as-is - signal conditioning.
