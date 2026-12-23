# DAC architectures

A **digital-to-analog converter** turns a binary code into an analog voltage or
current. Several architectures trade speed, area, and accuracy differently.

## The main families

| Architecture | How | Strength | Weakness |
|--------------|-----|----------|----------|
| **Binary-weighted** | sum currents/charges $1,2,4,\dots$ | simple, fast | huge element spread, poor matching |
| **R-2R ladder** | only two resistor values | great matching, compact | series resistance loading |
| **Current-steering** | switch weighted current sources to the output | very fast (GHz) | needs good current-source matching |
| **Thermometer/segmented** | $2^N-1$ equal units (often for MSBs) | monotonic, low glitch | area grows as $2^N$ |

Most real high-resolution DACs are **segmented**: thermometer-coded MSBs (for
monotonicity and low glitch) plus binary LSBs (for area). The ideal transfer is a
staircase - code in, proportional output out:

```plot
{"title": "Ideal 3-bit DAC transfer staircase (code -> output)", "xLabel": "input code", "yLabel": "output (LSB)", "xRange": [0, 8], "yRange": [0, 8], "grid": true, "series": [{"points": [[0,0],[1,0],[1,1],[2,1],[2,2],[3,2],[3,3],[4,3],[4,4],[5,4],[5,5],[6,5],[6,6],[7,6],[7,7]], "label": "DAC output", "color": "#2563eb"}]}
```

## INL and DNL: the two error metrics

- **DNL** (Differential Nonlinearity): how much each code **step** deviates from
  exactly 1 LSB. DNL worse than -1 LSB means a **missing code** (and possible
  non-monotonicity) - fatal in a feedback loop.
- **INL** (Integral Nonlinearity): the **accumulated** deviation of the staircase
  from the ideal straight line - it bends the transfer curve and creates
  distortion.

A real DAC's INL bows away from the ideal line; slide the bow magnitude:

```plot
{"title": "DAC INL: real curve bows off the ideal line (slide INL)", "xLabel": "input code (fraction of full-scale)", "yLabel": "output (fraction)", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "inl", "range": [0, 0.15], "value": 0.06, "label": "peak INL (fraction)"}], "functions": [{"expr": "x + inl*sin(3.14159*x)", "label": "real transfer", "color": "#dc2626"}, {"expr": "x", "label": "ideal", "color": "#94a3b8"}]}
```

```mermaid
flowchart LR
  CODE["digital code"] --> DEC["thermometer decode (MSBs)"]
  CODE --> BIN["binary weights (LSBs)"]
  DEC --> SUM["sum of weighted currents"]
  BIN --> SUM
  SUM --> OUT["analog output"]
```

```spice
* 3-bit binary-weighted current DAC into a load resistor
Ib0 0 out 1u
Ib1 0 out 2u
Ib2 0 out 4u
Rload out 0 10k
.dc Ib0 0 1u 1u
```

```python
bits = [1, 0, 1]                    # MSB..LSB, code = 5
weights = [4, 2, 1]
code = sum(b * w for b, w in zip(bits, weights))
Iunit = 1e-6
Iout = code * Iunit                 # binary-weighted current sum
peak_inl_lsb = 0.4                  # would-be spec
print(code, Iout, peak_inl_lsb)
```

**Real-world:** current-steering DACs drive cellular and Wi-Fi transmitters and
arbitrary-waveform generators at GHz rates; R-2R and segmented DACs sit in audio
codecs, instrumentation, and the feedback path of the SAR ADC in the next lesson.

**Next:** going the other way at Nyquist rates - flash, SAR, and pipeline ADCs.
