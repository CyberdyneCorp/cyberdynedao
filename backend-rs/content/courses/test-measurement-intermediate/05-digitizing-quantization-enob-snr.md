# Digitizing: quantization, ENOB & SNR

Almost every modern instrument **digitizes** the signal with an **ADC**, so the
quality of that conversion sets a hard floor on the measurement. Understanding the
digitizing chain — quantization, SNR, and effective bits — is essential to knowing
what your numbers really mean (and ties to the sampling/aliasing lessons).

**Quantization** — an N-bit ADC maps a continuous voltage to one of **2ᴺ** levels,
each a step of `Δ = V_range / 2ᴺ`. The rounding to the nearest level introduces
**quantization error** of up to ±½ LSB — an unavoidable noise.

**The ideal SNR of an N-bit ADC** (the famous formula):

$$ \text{SNR} \approx 6.02N + 1.76 \ \text{dB} $$

Each **bit adds ~6 dB** of dynamic range. An 8-bit ADC → ~50 dB; 12-bit → ~74 dB;
16-bit → ~98 dB. This is the **best case** (ideal, full-scale sine, Nyquist
sampling).

```plot
{"title": "Ideal ADC SNR vs resolution (SNR ≈ 6.02·N + 1.76 dB)", "xLabel": "ADC bits (N)", "yLabel": "ideal SNR (dB)", "xRange": [1, 24], "yRange": [0, 150], "functions": [{"expr": "6.02 * x + 1.76", "label": "6.02N + 1.76", "color": "#2563eb"}]}
```

**ENOB (Effective Number Of Bits)** — real converters fall short of the ideal
because of added noise, distortion, jitter, and nonlinearity. ENOB is the **actual**
resolution, back-calculated from the **measured** SINAD (signal-to-noise-and-
distortion):

$$ \text{ENOB} = \frac{\text{SINAD(dB)} - 1.76}{6.02} $$

A "16-bit" ADC delivering 13 ENOB has the *real* performance of a perfect 13-bit
part — so **ENOB, not the marketing bit count, is the spec that matters.**

**What steals ENOB:**

- **Thermal/electronic noise** in the front end.
- **Clock jitter** — timing uncertainty on the sample clock causes amplitude error
  that **worsens with signal frequency** (a fast-slewing signal sampled a little
  early/late has a big voltage error). At high frequencies, jitter often **limits
  ENOB** more than the ADC bits do.
- **Distortion / nonlinearity** (INL/DNL) — adds harmonics that count against
  SINAD.

**Improving effective resolution:**

- **Oversampling & averaging** — sampling faster than needed and averaging spreads
  quantization noise over more bandwidth; decimating recovers **extra bits**
  (~½ bit per 4× oversampling). The basis of **delta-sigma** ADCs and scope
  "high-res" modes.
- **Dithering** — adding a tiny noise can *linearise* and, with averaging, resolve
  below 1 LSB.

The takeaway: digitizing imposes a **quantization noise floor** (~6 dB/bit), but
real-world noise, jitter, and distortion mean **ENOB < N**. Knowing the **ENOB** of
your instrument's front end tells you the true smallest signal you can resolve —
which you'll compute next.
