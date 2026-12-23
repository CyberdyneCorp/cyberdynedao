# PA linearization: back-off, predistortion, Doherty

Modern signals (OFDM, high-order QAM) have a high **peak-to-average power ratio
(PAPR)** — large momentary peaks. To keep peaks below $P_{1\text{dB}}$, the simple
fix is **back-off**: run the PA well below saturation. It works but is *wasteful*,
because efficiency collapses at low output.

```plot
{"title": "Back-off kills efficiency; Doherty recovers it", "xLabel": "output power below peak (dB back-off)", "yLabel": "drain efficiency (%)", "xRange": [0, 12], "yRange": [0, 80], "functions": [{"expr": "65*exp(-0.18*x)", "label": "Class B (collapses)", "color": "#dc2626"}, {"expr": "62 - 1.5*x", "label": "Doherty (flat over back-off)", "color": "#2563eb"}], "points": [{"x": 6, "y": 50, "label": "typical 6 dB back-off", "color": "#16a34a", "size": 6}]}
```

Better approaches recover efficiency *and* linearity:

- **Digital predistortion (DPD)** — pre-warp the input with the *inverse* of the
  PA's distortion so the cascade is linear; the dominant technique in modern
  basestations and phones.
- **Doherty PA** — a **main** amplifier plus a **peaking** amplifier that turns on
  only for peaks, with an output-combining network (a quarter-wave line) that
  keeps efficiency high across a wide back-off range.
- **Envelope tracking (ET)** — modulate the supply voltage to follow the signal
  envelope so the device stays near saturation (efficient) instantly.

```mermaid
flowchart LR
  IN["RF in (high PAPR)"] --> SPLIT["splitter"]
  SPLIT --> MAIN["main PA (Class AB, always on)"]
  SPLIT --> PEAK["peaking PA (Class C, on at peaks)"]
  MAIN --> COMB["λ/4 combiner (load modulation)"]
  PEAK --> COMB
  COMB --> ANT["antenna"]
```

The choice is a system trade: DPD adds DSP, Doherty adds RF complexity, ET adds a
fast supply modulator — all to claw back the efficiency back-off throws away.

**Next:** generating clean, agile carriers — RF PLLs.
