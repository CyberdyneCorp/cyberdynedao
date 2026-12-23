# Jitter & phase noise

No clock edge lands exactly on time. **Jitter** is that timing error in the *time*
domain; **phase noise** is the same thing in the *frequency* domain — they are two
views of one phenomenon.

- **Jitter** — deviation of edges from their ideal instants, measured as
  **period jitter**, **cycle-to-cycle**, or accumulated **long-term** jitter (in
  picoseconds RMS).
- **Phase noise** $\mathcal{L}(f)$ — the power in noise sidebands a distance
  $f$ from the carrier, in **dBc/Hz**. A clean oscillator's spectrum is a sharp
  spike; a noisy one has fat skirts.

```plot
{"title": "Phase noise: skirts around the carrier (sidebands)", "xLabel": "offset from carrier (arb.)", "yLabel": "relative power", "xRange": [-4, 4], "yRange": [0, 1.1], "functions": [{"expr": "exp(-8*x^2)", "label": "clean oscillator", "color": "#2563eb"}, {"expr": "exp(-0.7*x^2)", "label": "noisy: wide skirts", "color": "#dc2626"}]}
```

Integrating the phase-noise curve over a frequency band gives the **RMS jitter**
in that band — the bridge between the two domains. Jitter sources include
**thermal/flicker** noise inside the oscillator, **supply/substrate** coupling,
and **reference** noise filtered by the PLL.

Why it matters: in a high-speed link, jitter eats into the **eye diagram** and
raises the bit-error rate; in an ADC, **aperture jitter** $\sigma_t$ caps the SNR
of a sine at frequency $f_{in}$ to $\mathrm{SNR} = -20\log_{10}(2\pi f_{in}\sigma_t)$
— at GHz inputs even femtoseconds of jitter dominate.

**Next:** using PLLs to build any frequency you want — synthesis.
