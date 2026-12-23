# Measurement fundamentals

A number from a sensor is meaningless without knowing **how good it is**. The
language of measurement quality is precise, and engineers must use it precisely.

## Accuracy vs precision (not the same thing)

- **Accuracy** - how close readings are to the **true** value (correct on
  average; no bias).
- **Precision** - how close repeated readings are to **each other** (low
  scatter), regardless of whether they're correct.

The classic dartboard: tight cluster off-center = precise but inaccurate;
scattered around the bullseye = accurate but imprecise. You want both. Here two
sensors sample the same true value - one is biased (accurate-no, precise-yes),
one is noisy (accurate-yes, precise-no):

```plot
{"title": "Accuracy vs precision: readings around a true value of 5", "xLabel": "sample number", "yLabel": "reading", "xRange": [0, 10], "yRange": [3, 8], "grid": true, "functions": [{"expr": "5", "label": "true value", "color": "#16a34a"}], "series": [{"points": [[1, 6.4], [2, 6.5], [3, 6.45], [4, 6.55], [5, 6.4], [6, 6.5], [7, 6.48], [8, 6.52], [9, 6.46], [10, 6.5]], "label": "precise but biased", "color": "#2563eb"}, {"points": [[1, 4.2], [2, 5.9], [3, 4.5], [4, 6.1], [5, 4.0], [6, 5.7], [7, 4.8], [8, 5.5], [9, 4.3], [10, 5.8]], "label": "accurate but noisy", "color": "#dc2626"}]}
```

## Error, resolution, and the budget

- **Error** = measured value - true value. Split into **systematic** (bias,
  repeatable - calibrate it out) and **random** (noise - average it down).
- **Resolution** - the smallest change the instrument can show. A 12-bit ADC over
  a 3.3 V range resolves $3.3 / 2^{12} \approx 0.8\,$mV.
- **Error budget** - real measurements combine many independent errors. Random
  ones add in quadrature: $\sigma_{total} = \sqrt{\sigma_1^2 + \sigma_2^2 + \dots}$.

## Calibration

**Calibration** compares your instrument against a **known reference** (a traceable
standard) and builds a correction. A simple two-point calibration finds gain and
offset:

$$y_{true} = m\,(y_{raw}) + c.$$

This is how a scale is "zeroed and spanned," and why lab instruments carry a
calibration sticker with an expiry date.

## SI units and traceability

Every trustworthy measurement traces back to the **SI base units** (metre,
kilogram, second, ampere, kelvin, mole, candela), now defined by fixed constants
of nature. **Traceability** - an unbroken chain of calibrations up to a national
standard - is what lets a measurement in one lab be trusted in another.

```matlab
bits = 12; Vref = 3.3;
resolution = Vref / 2^bits;       % ~0.806 mV per LSB
% two-point cal: raw 0.10 -> true 0.00, raw 0.90 -> true 1.00
m = (1.00 - 0.00)/(0.90 - 0.10);  c = -m*0.10;
```

```python
bits, Vref = 12, 3.3
resolution = Vref / 2**bits       # ~0.806 mV per LSB
m = (1.00 - 0.00)/(0.90 - 0.10);  c = -m*0.10  # two-point cal
```

> **Practical insight:** you can **average away** random error (precision
> improves as $1/\sqrt{N}$) but you can only **calibrate away** systematic error.
> Know which one you have before you try to fix it.

**Next:** the enemy of every measurement - noise and bad grounding.
