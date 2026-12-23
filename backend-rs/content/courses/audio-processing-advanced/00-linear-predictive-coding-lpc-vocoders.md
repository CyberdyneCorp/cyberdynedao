# Linear predictive coding (LPC) & vocoders

**Linear predictive coding** is the source-filter model turned into math. It
predicts each speech sample from a weighted sum of the previous $p$ samples:

$$\hat x[n] = \sum_{k=1}^{p} a_k\,x[n-k],$$

and chooses the coefficients $a_k$ to minimise the prediction error. Those
coefficients describe an all-pole filter $1/A(z)$ — a compact model of the
**vocal tract** whose resonances are exactly the **formants**. The leftover
prediction error (the **residual**) is the **source** excitation.

That split is hugely efficient: instead of sending the waveform, send a few LPC
coefficients per frame plus a description of the excitation. A **vocoder**
(voice-coder) does exactly this — at the decoder, drive the LPC filter with a
pitch-pulse train (voiced) or noise (unvoiced) and regenerate speech. The LPC
spectrum traces the **envelope** over the detailed harmonic spectrum:

```plot
{"title": "LPC models the spectral envelope (formant peaks)", "xLabel": "frequency (rel.)", "yLabel": "magnitude (dB, rel.)", "xRange": [0, 10], "yRange": [0, 1.2], "functions": [{"expr": "exp(-5*(x-1.5)^2)+0.75*exp(-5*(x-4.5)^2)+0.5*exp(-5*(x-7.5)^2)", "label": "LPC envelope (vocal tract)", "color": "#2563eb"}, {"expr": "(exp(-5*(x-1.5)^2)+0.75*exp(-5*(x-4.5)^2)+0.5*exp(-5*(x-7.5)^2))*(0.6+0.4*cos(2*pi*x))", "label": "detailed harmonic spectrum", "color": "#94a3b8"}]}
```

LPC powered early cellular speech codecs (GSM, the famous Speak & Spell) and its
descendants — **CELP** and the **LSP/LSF** coefficient representations — still
underlie modern low-bitrate speech coding. It is also the bridge to neural
vocoders (last lesson).

**Next:** coding for music, where the *ear* sets the budget.
