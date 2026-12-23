# Fixed-point & quantization effects

Textbook DSP assumes infinite-precision real numbers. Real DSP runs on hardware
with **finite word length** - 16-bit fixed-point on a cheap microcontroller, or
floating-point on a DSP core - and that finiteness introduces errors you must
budget for.

## Quantization of the signal: the noise floor

An ADC with $B$ bits represents a signal in $2^B$ levels; rounding to the nearest
level adds **quantization noise**. For a full-scale signal the best-case
signal-to-quantization-noise ratio is the famous rule:

$$\mathrm{SQNR} \approx 6.02\,B + 1.76 \;\text{dB}.$$

**Every bit buys about 6 dB.** A 16-bit ADC gives ~98 dB of dynamic range; a
12-bit one ~74 dB. Slide the bit depth to see the noise floor drop ~6 dB per bit:

```plot
{"title": "ADC dynamic range: SQNR = 6.02 B + 1.76 dB (slide bit depth)", "xLabel": "signal amplitude (relative)", "yLabel": "SQNR (dB)", "xRange": [0, 1], "yRange": [0, 110], "grid": true, "controls": [{"name": "B", "range": [4, 16], "value": 12, "label": "ADC bits B"}], "functions": [{"expr": "6.02*B + 1.76 + 20*log10(x + 0.001)", "label": "SQNR vs level"}]}
```

## Word length, overflow, and scaling

In fixed-point, sums can exceed the largest representable value - **overflow**.
Two-s-complement overflow **wraps** (a big positive becomes a big negative -
catastrophic), so DSP hardware offers **saturation** (clamp at the rail) instead.
The defence is careful **scaling**: keep intermediate values inside range, often
using guard bits in the accumulator.

## Coefficient quantization

Rounding the **filter coefficients** to finite word length moves the poles and
zeros (we saw this in the structures lesson). A sharp, high-order filter with
poles hugging the unit circle is the most fragile - which is exactly why you ship
it as **second-order sections**, where each pole pair is far less sensitive.

## Limit cycles and dither

- **Limit cycles** - quantization inside an IIR feedback loop can trap it in a
  small self-sustaining oscillation even with zero input. Mitigate with enough
  word length or specific rounding.
- **Dither** - adding a tiny bit of noise *before* quantizing **decorrelates** the
  quantization error from the signal, trading a faint hiss for the removal of ugly
  harmonic distortion. Audio and imaging rely on it.

```mermaid
flowchart LR
  X["analog x(t)"] --> SH["sample & hold"]
  SH --> DTH["+ dither"]
  DTH --> Q["quantize to B bits"]
  Q --> XD["x[n] (with noise floor)"]
```

```matlab
B = 12; full = 1.0;
q = full/2^(B-1);                  % quantization step
xq = round(x/q)*q;                 % quantize
sqnr = 6.02*B + 1.76;              % dB, full-scale sinusoid
xd = round((x + (rand(size(x))-0.5)*q)/q)*q;  % with dither
```

```python
import numpy as np
B, full = 12, 1.0
q = full/2**(B-1)                  # quantization step
xq = np.round(x/q)*q               # quantize
sqnr = 6.02*B + 1.76               # dB
rng = np.random.default_rng(0)
xd = np.round((x + (rng.random(x.shape)-0.5)*q)/q)*q   # with dither
```

> **Practical insight:** pick your number format by the job - **16-bit
> fixed-point** is plenty for voice and control loops and is cheap/low-power;
> **floating-point** saves you from scaling headaches when dynamic range is wide.
> When in doubt, simulate the fixed-point effects before committing to hardware.

**Next:** design and apply real FIR and IIR filters in code.
