# Pulse compression & the matched filter

The Basics course exposed a tension: long pulses carry the energy needed for
range, but **short** pulses give fine range resolution. **Pulse compression**
escapes it. Transmit a long pulse whose frequency sweeps — a **chirp** of
bandwidth $B$ — then on receive pass it through a **matched filter**.

The matched filter is the time-reversed conjugate of the transmitted waveform; it
maximises output SNR and compresses the long chirp into a narrow peak whose width
is set by the **bandwidth**, not the pulse length:

$$\Delta R = \frac{c}{2 B}.$$

You get the energy of a long pulse and the resolution of a short one. The
**compression ratio** is $\tau B$ (time-bandwidth product). The matched-filter
output is a sharp peak (a sinc-like main lobe) flanked by **range sidelobes**:

```plot
{"title": "Matched-filter output: a sharp compressed peak", "xLabel": "range offset (resolution cells)", "yLabel": "normalised output", "xRange": [-6, 6], "yRange": [-0.3, 1.1], "functions": [{"expr": "sin(3.14159*x)/(3.14159*x)", "label": "compressed response", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "target peak", "color": "#dc2626", "size": 7}]}
```

Those sidelobes can mask a weak target near a strong one, so the chirp is usually
**windowed** (tapered) to suppress them, trading a slightly wider main lobe for
much lower sidelobes — the same window trade-off as in antenna design and the FFT.

**Next:** stating range and velocity resolution precisely.
