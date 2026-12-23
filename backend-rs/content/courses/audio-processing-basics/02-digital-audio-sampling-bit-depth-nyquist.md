# Digital audio: sampling, bit depth & Nyquist

To store sound, we **sample** the pressure wave — measure it at a fixed rate
$f_s$ (the **sample rate**) and round each measurement to a finite number of
levels (the **bit depth**).

**Sample rate.** CD audio uses $f_s = 44\,100\,\text{Hz}$, i.e. 44 100 numbers per
second per channel. The **Nyquist–Shannon theorem** says you can perfectly
capture every frequency *below* half the sample rate:

$$f_\text{max} = \frac{f_s}{2}\quad\text{(the Nyquist frequency)}.$$

So $44.1\,\text{kHz}$ covers the whole $20\,\text{kHz}$ hearing range with margin. Sample
too slowly and frequencies above Nyquist **alias** — they fold back and
masquerade as lower tones, an unfixable artefact. An **anti-aliasing** low-pass
filter before the sampler prevents it. Below, a fast tone (blue) sampled too
slowly is mistaken for the slow red alias:

```plot
{"title": "Aliasing: an under-sampled fast tone looks slow", "xLabel": "time (s)", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.2, 1.2], "functions": [{"expr": "sin(2*pi*9*x)", "label": "true 9 Hz tone", "color": "#2563eb"}, {"expr": "sin(2*pi*1*x)", "label": "1 Hz alias seen by sampler", "color": "#dc2626"}]}
```

**Bit depth.** 16-bit audio has $2^{16}=65\,536$ levels; the rounding error
(**quantization noise**) sets the dynamic range at about $6\,\text{dB}$ per bit, so
16-bit gives $\approx 96\,\text{dB}$ — quiet noise floor under loud peaks. 24-bit studio
audio buys extra headroom.

**Next:** the listener those numbers are ultimately for.
