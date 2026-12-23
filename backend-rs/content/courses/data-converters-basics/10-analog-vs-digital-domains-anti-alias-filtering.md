# Analog vs digital domains & anti-alias filtering

A mixed-signal system lives in two worlds. The **analog domain** is continuous
in time and amplitude — sensors, amplifiers, real voltages. The **digital
domain** is discrete in both — numbers a processor can store and compute on.
Converters are the gateways: the ADC goes analog → digital, the DAC digital →
analog.

```mermaid
flowchart LR
  SENS["sensor (analog)"] --> AAF["anti-alias filter"]
  AAF --> SH["sample & hold"]
  SH --> ADC["ADC"]
  ADC --> DSP["DSP / CPU (digital)"]
  DSP --> DAC["DAC"]
  DAC --> RCF["reconstruction filter"]
  RCF --> OUT["analog output"]
```

The **anti-alias filter (AAF)** is non-negotiable. From the sampling lesson, any
energy above $f_s/2$ folds back as an alias you can never remove later. So a
low-pass filter must attenuate everything above the Nyquist frequency **before**
the sampler:

```plot
{"title": "Anti-alias filter: reject everything above f_s/2", "xLabel": "frequency / (f_s/2)", "yLabel": "gain", "xRange": [0, 4], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+(x)^8)", "label": "low-pass AAF response", "color": "#2563eb"}], "points": [{"x": 1, "y": 0, "label": "Nyquist f_s/2", "color": "#dc2626", "size": 6}]}
```

A sharp brick-wall filter is hard, so designers often **oversample** to push the
Nyquist edge well above the band of interest, relaxing the filter — the idea the
Intermediate course builds on with sigma-delta converters.

**Next:** test what you've learned.
