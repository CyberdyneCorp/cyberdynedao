# Digital modulation & BER: PSK and QAM

To send bits we vary the carrier. The two workhorses:

- **PSK** (phase-shift keying) — encode bits in the carrier's **phase**. BPSK = 2
  phases (1 bit/symbol), QPSK = 4 phases (2 bits/symbol).
- **QAM** (quadrature amplitude modulation) — vary **amplitude *and* phase**,
  packing more bits per symbol: 16-QAM = 4 bits, 64-QAM = 6 bits, 256-QAM = 8 bits.

A **constellation diagram** plots the allowed symbols as points in the I/Q plane.
The catch: the more points you cram in, the closer they sit, so noise more easily
pushes a received point into a neighbour's region → a **bit error**.

We measure this with the **bit error rate (BER)** versus $E_b/N_0$ (energy per bit
over noise). BER falls steeply as SNR rises, and denser constellations need *more*
SNR for the same BER:

```plot
{"title": "BER falls as SNR rises (denser modulation needs more SNR)", "xLabel": "Eb/N0 (linear)", "yLabel": "bit error rate (relative)", "xRange": [0.2, 10], "yRange": [0, 0.55], "functions": [{"expr": "0.5*exp(-x)", "label": "BPSK/QPSK (robust)", "color": "#16a34a"}, {"expr": "0.5*exp(-x/4)", "label": "16-QAM (denser)", "color": "#dc2626"}]}
```

This is the core trade-off of **adaptive modulation** in LTE/5G: when SNR is high,
use 256-QAM for speed; when it drops, fall back to QPSK to stay connected. The
modulation is chosen per user, per moment, from the measured channel.

**Next:** the technique that made wideband wireless practical — OFDM.
