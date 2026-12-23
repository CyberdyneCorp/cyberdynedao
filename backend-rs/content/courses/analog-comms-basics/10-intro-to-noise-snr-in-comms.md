# Intro to noise & SNR in comms

Every channel adds **noise** — chiefly **thermal noise**, the random motion of
electrons, modelled as **additive white Gaussian noise (AWGN)**: flat across
frequency, Gaussian in amplitude. The quality of a recovered message is set by
the **signal-to-noise ratio**,

$$\mathrm{SNR} = \frac{P_{\text{signal}}}{P_{\text{noise}}},\qquad
\mathrm{SNR}_{\mathrm{dB}} = 10\log_{10}\mathrm{SNR}.$$

Two levers raise SNR: more **signal power**, or less **noise power**. Noise power
$= N_0 B$ grows with bandwidth, so a wider receiver lets in more noise — one
reason we filter tightly around the wanted signal. Output SNR climbs linearly
with transmitted power; on a dB scale that is the familiar straight line:

```plot
{"title": "Output SNR vs transmitted power (SNR in dB = 10·log10 P)", "xLabel": "transmitted power (linear)", "yLabel": "SNR (dB)", "xRange": [0.5, 20], "yRange": [-4, 16], "functions": [{"expr": "10*log10(x)", "label": "SNR (dB) = 10·log10(P)", "color": "#2563eb"}], "points": [{"x": 2, "y": 3.01, "label": "+3 dB per doubling", "color": "#dc2626", "size": 6}, {"x": 4, "y": 6.02, "color": "#dc2626", "size": 6}]}
```

A few rules of thumb that frame the whole course:

- Doubling signal power adds $\approx 3\text{ dB}$ of SNR.
- Halving the receiver bandwidth (when allowed) also adds $\approx 3\text{ dB}$.
- Different modulation schemes turn a given received SNR into very different
  *output* SNR — the heart of the Advanced track.

DSB-SC and AM, recovered coherently, give roughly the same output SNR as sending
the baseband signal directly; AM with envelope detection is a few dB worse
because of the carrier. The big SNR wins come from FM — which we build toward
next.

**Next:** test what you've learned.
