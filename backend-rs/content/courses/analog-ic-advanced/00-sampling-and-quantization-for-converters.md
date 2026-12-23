# Sampling and quantization for converters

A data converter bridges the continuous analog world and the discrete digital
one. Two operations define it: **sampling** in time and **quantization** in
amplitude. Each has a fundamental limit.

## Sampling and the Nyquist criterion

Sampling at rate $f_s$ captures a signal exactly only if its bandwidth is below
$f_s/2$ (the **Nyquist frequency**). Break this and high frequencies **alias** -
fold down and masquerade as low frequencies that you can never remove afterward.
That is why every ADC has an **anti-alias filter** in front. The aliased
frequency of a tone $f_0$ is its distance to the nearest multiple of $f_s$.

## Quantization noise and SNR

Rounding a continuous value to the nearest of $2^N$ levels introduces an error of
up to $\pm \tfrac{1}{2}$ LSB. Modeled as uniform white noise, it has power
$\Delta^2/12$ (with $\Delta$ the step size), giving the famous ideal SNR:

$$\text{SNR} = 6.02\,N + 1.76\ \text{dB}.$$

Every extra **bit buys ~6 dB**. Slide the bit count and watch the line climb:

```plot
{"title": "Ideal converter SNR = 6.02 N + 1.76 dB (slide a scale factor)", "xLabel": "resolution N (bits)", "yLabel": "SNR (dB)", "xRange": [4, 20], "yRange": [0, 130], "grid": true, "controls": [{"name": "g", "range": [0.9, 1.1], "value": 1, "label": "process scale factor"}], "functions": [{"expr": "g*(6.02*x + 1.76)", "label": "SNR"}]}
```

## ENOB: the honest resolution

Real converters fall short of the ideal because of noise and distortion. Invert
the formula on the **measured** SNDR (signal-to-noise-and-distortion ratio) to get
the **effective number of bits**:

$$\text{ENOB} = \frac{\text{SNDR} - 1.76}{6.02}.$$

A "16-bit" ADC with 14.5 ENOB is honest about delivering 14.5 real bits.

## Oversampling: trading speed for resolution

Quantization noise power is fixed, but it spreads over the whole $0$ to $f_s/2$
band. **Oversample** by a factor $OSR = f_s/(2 f_B)$ and only a fraction lands in
your signal band - so digitally filtering away the rest gains

$$\Delta\text{SNR} = 10\log_{10}(OSR)\ \text{dB} \;=\; 3\,\text{dB per doubling}.$$

This is the seed of the delta-sigma converter four lessons on.

```mermaid
flowchart LR
  IN["analog in"] --> AAF["anti-alias filter (< fs/2)"]
  AAF --> SH["sample & hold (fs)"]
  SH --> Q["quantize (N bits)"]
  Q --> OUT["digital code"]
```

```spice
* Behavioral sample-and-hold front end (ngspice/Verilog-A style)
.model sw SW(Ron=100 Roff=1G Vt=0.5)
Ssh in cap clk 0 sw
Csh cap 0 1p
.tran 1n 1u
```

```python
import math

N = 12
snr_ideal = 6.02 * N + 1.76         # dB
sndr_meas = 68.0                    # measured SNDR (dB)
enob = (sndr_meas - 1.76) / 6.02
osr = 64
osr_gain = 10 * math.log10(osr)     # dB from oversampling
print(snr_ideal, enob, osr_gain)
```

**Real-world:** sampling and quantization theory sets the resolution of audio
ADCs, camera sensors, software-defined radios, and oscilloscopes. The
6 dB-per-bit and 3 dB-per-octave rules are the back-of-envelope tools every
mixed-signal architect reaches for first.

**Next:** the converters that turn codes back into voltages - DACs.
