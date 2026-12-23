# Nyquist-rate ADCs

A **Nyquist-rate ADC** samples close to twice the signal bandwidth and resolves
each sample directly (no oversampling). Three architectures dominate, trading
speed against resolution and power.

## Flash: fast and hungry

A **flash** ADC compares the input against all $2^N-1$ thresholds at once with a
bank of comparators, then encodes the result in one clock - the **fastest** ADC.
The cost is brutal: comparator count (and power, area) grows as $2^N$, so flash
is practical only to ~6-8 bits. It is the engine inside oscilloscopes and the
sub-ADCs of pipelines.

## SAR: the binary-search workhorse

A **successive-approximation** ADC does a **binary search**: a DAC and one
comparator test the MSB, then each lower bit, halving the uncertainty each step.
It takes $N$ clock cycles but uses almost no static power, dominating the
medium-speed, 8-16 bit space (sensors, IoT, instrumentation). Watch the search
home in - press Play:

```plot
{"title": "SAR binary search converging on the input (press Play)", "xLabel": "approximation step", "yLabel": "DAC guess (fraction of FS)", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "animate": {"param": "t", "range": [0, 8], "label": "SAR step"}, "functions": [{"expr": "0.62", "label": "input sample", "color": "#94a3b8"}], "points": [{"xExpr": "t", "yExpr": "0.5 + 0.25*sign(0.62-0.5) - 0.125*(t>2) + 0.0625*(t>3)", "label": "DAC guess", "color": "#dc2626", "size": 7, "trail": true}]}
```

## Pipeline: speed and resolution together

A **pipeline** ADC splits the conversion into stages: each stage resolves a few
bits, amplifies the **residue** (what is left), and passes it down the line. With
stages working concurrently on different samples it sustains high throughput at
12-14 bits - the classic choice for video and communications.

## The tradeoff map

```plot
{"title": "ADC architecture map: speed vs resolution", "xLabel": "resolution (bits)", "yLabel": "sample rate (log feel, GS/s)", "xRange": [4, 20], "yRange": [0, 12], "grid": true, "points": [{"x": 6, "y": 10, "label": "flash", "color": "#dc2626", "size": 8}, {"x": 12, "y": 5, "label": "pipeline", "color": "#2563eb", "size": 8}, {"x": 14, "y": 1, "label": "SAR", "color": "#16a34a", "size": 8}, {"x": 18, "y": 0.3, "label": "delta-sigma", "color": "#9333ea", "size": 8}]}
```

```mermaid
flowchart LR
  IN["sample"] --> S1["stage 1: resolve k bits"]
  S1 --> R1["x2^k residue amplify"]
  R1 --> S2["stage 2"]
  S2 --> SN["... stage n"]
  SN --> ALIGN["digital align + correct"]
  ALIGN --> OUT["N-bit code"]
```

```spice
* SAR core: comparator + capacitive DAC array (behavioral skeleton)
Vin in 0 0.62
Acmp out in dacout comparator
.model comparator d_comparator
.tran 1n 1u
```

```python
def sar_convert():
    vin, vref, nbits = 0.62, 1.0, 8
    code, guess = 0, 0.0
    for i in range(nbits):
        step = vref / (2 ** (i + 1))
        if vin > guess + step:
            guess += step
            code |= 1 << (nbits - 1 - i)
    return code, guess


print(sar_convert())                # binary-search result for 0.62 * FS
```

**Real-world:** flash lives in oscilloscopes and 100G optical links; SAR is the
default ADC in microcontrollers, medical sensors, and battery devices; pipeline
digitizes camera, radar, and cellular base-station signals.

**Next:** trading raw speed for stunning resolution - delta-sigma converters.
