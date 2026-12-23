# The ADC: sampling & quantization

The **analog-to-digital converter** (ADC) is where the physical world becomes
numbers. It does two distinct things, and confusing them causes most beginner
errors:

1. **Sampling** - chopping the continuous signal into snapshots at a fixed rate
   $f_s$ (sampling in **time**).
2. **Quantization** - rounding each snapshot to the nearest of a finite set of
   levels (sampling in **amplitude**).

```mermaid
flowchart LR
  A["analog signal"] --> SH["sample & hold"]
  SH --> Q["quantize to levels"]
  Q --> D["digital code"]
```

## Resolution and the LSB

An $N$-bit ADC has $2^N$ levels spanning its reference voltage $V_{ref}$. The
smallest step, the **least significant bit** (LSB), is

$$\text{LSB} = \frac{V_{ref}}{2^N}.$$

A 12-bit ADC over 3.3 V has 4096 levels and an LSB of about 0.8 mV. More bits =
finer staircase. Watch the staircase get smoother as bits increase:

```plot
{"title": "Quantization staircase: a ramp digitized at N bits (slide N)", "xLabel": "input (fraction of full scale)", "yLabel": "quantized output", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "controls": [{"name": "N", "range": [1, 5], "value": 3, "label": "resolution bits N"}], "functions": [{"expr": "floor(x*pow(2,N))/pow(2,N)", "label": "quantized ramp"}, {"expr": "x", "label": "ideal", "color": "#94a3b8"}]}
```

## Quantization error

Rounding introduces an error of at most half an LSB. Treated as noise, it limits
the best possible **signal-to-noise ratio** of an ideal converter:

$$\text{SNR}_{max} \approx 6.02\,N + 1.76 \ \text{dB}.$$

Every extra bit buys you about 6 dB. The sawtooth error between input and
quantized output is the quantization noise (slide bits to shrink it):

```plot
{"title": "Quantization error sawtooth (slide bits N)", "xLabel": "input (fraction of full scale)", "yLabel": "error (LSB)", "xRange": [0, 1], "yRange": [-0.1, 1.1], "grid": true, "controls": [{"name": "N", "range": [2, 6], "value": 4, "label": "bits N"}], "functions": [{"expr": "(x - floor(x*pow(2,N))/pow(2,N))*pow(2,N)", "label": "error in LSBs"}]}
```

## ADC architectures: pick your trade-off

| Type | Speed | Resolution | How it works | Use |
|------|-------|-----------|--------------|-----|
| **Flash** | fastest | low (8 bit) | $2^N - 1$ comparators at once | scopes, RF |
| **SAR** | medium | 8-18 bit | binary search, one bit/step | the workhorse MCU ADC |
| **Sigma-delta** | slow | very high (24 bit) | oversample + noise-shape + filter | audio, precision sensors |

## ENOB: the honest resolution

A datasheet might say 16 bits, but real noise and distortion mean fewer
*effective* bits. The **effective number of bits** comes from the measured SNR:

$$\text{ENOB} = \frac{\text{SNR}_{dB} - 1.76}{6.02}.$$

```matlab
N = 12; Vref = 3.3;
lsb = Vref / 2^N;                 % ~0.806 mV
snr_max = 6.02*N + 1.76;          % ~74 dB ideal
```

```python
N, Vref = 12, 3.3
lsb = Vref / 2**N                 # ~0.806 mV
snr_max = 6.02*N + 1.76           # ~74 dB ideal
```

> **Practical insight:** don't pay for bits you can't use - if your front-end
> noise is 1 mV, a 16-bit ADC over 3.3 V (50 microvolt LSB) is wasted. Match the
> ADC's ENOB to your signal's real noise floor.

**Next:** going the other way - the DAC and reconstruction.
