# Pre-emphasis & de-emphasis

FM noise has a quirk: after the discriminator, the noise **power spectral density
rises with frequency** (a *parabolic*, $f^2$, noise spectrum). So the
high-frequency end of the message — where audio energy is naturally weakest —
suffers the worst SNR. Treble hiss.

The fix is a matched pair of filters:

- **Pre-emphasis** at the transmitter: boost the high frequencies of the message
  *before* modulating, with a high-pass-ish shelf (time constant $\tau = 75\,\mu
  \text{s}$ in the US, $50\,\mu\text{s}$ in Europe).
- **De-emphasis** at the receiver: the exact inverse low-pass *after* detection,
  cutting the highs back down.

The message comes out flat — but the de-emphasis low-pass also attenuates the
high-frequency *noise*, which was never boosted. Net gain in high-frequency SNR
for free:

```plot
{"title": "Pre-emphasis boosts highs; de-emphasis (inverse) cuts noise there", "xLabel": "frequency (× corner)", "yLabel": "relative gain", "xRange": [0.1, 12], "yRange": [0, 3.5], "functions": [{"expr": "sqrt(1 + x*x)", "label": "pre-emphasis (TX boost)", "color": "#2563eb"}, {"expr": "1/sqrt(1 + x*x)", "label": "de-emphasis (RX cut)", "color": "#dc2626"}, {"expr": "1", "label": "net message response (flat)", "color": "#16a34a"}]}
```

The blue and red curves are reciprocals, so their product (green) is flat — the
*message* is unchanged — but noise added in the channel only meets the red cut,
gaining several dB of high-frequency SNR. Broadcast FM, vinyl records (RIAA), and
tape (Dolby) all use this same trick of shaping the signal to dodge where the
noise lives.

**Next:** crossing the bridge to digital — sampling.
