# Multiplexing (FDM/TDM) & a system case study

A single channel usually carries **many** signals at once via **multiplexing**.
Two complementary schemes:

- **Frequency-division multiplexing (FDM)** — give each signal its own slice of
  the **spectrum**. Each message modulates a different carrier; they ride
  side-by-side and a bank of band-pass filters separates them at the far end.
  This *is* radio and TV broadcasting, and the FM stereo subcarrier.
- **Time-division multiplexing (TDM)** — give each signal its own slice of
  **time**. Sample several signals in turn and interleave their PAM/PCM samples
  into one fast stream; a synchronized switch sorts them out. The basis of digital
  telephony (the T1/E1 hierarchy).

FDM and TDM are duals — one partitions frequency, the other time — and both end in
a demultiplexer that recovers each user:

```mermaid
flowchart LR
  U1["user 1"] --> MUX["multiplexer (FDM: by freq / TDM: by time slot)"]
  U2["user 2"] --> MUX
  U3["user 3"] --> MUX
  MUX --> CH["shared channel"]
  CH --> DMX["demultiplexer"]
  DMX --> O1["user 1"]
  DMX --> O2["user 2"]
  DMX --> O3["user 3"]
```

**Case study — broadcast FM stereo.** It stacks everything we've covered. The
baseband is built by **FDM**: the L+R sum sits at audio ($0$–$15\text{ kHz}$), a
$19\text{ kHz}$ pilot tone marks the reference, and the L−R difference is
DSB-SC-modulated onto a $38\text{ kHz}$ subcarrier above it. That composite signal
is **pre-emphasized**, then **frequency-modulated** ($\Delta f = 75\text{ kHz}$,
$B \approx 180\text{ kHz}$ by Carson's rule) onto the station's RF carrier. At the
receiver: a **superheterodyne** front end tunes the station and brings it to the
$10.7\text{ MHz}$ **IF**, a **limiter + PLL discriminator** demodulates the FM,
**de-emphasis** flattens the audio and tames the highs, and finally the pilot,
sum and difference are de-multiplexed and combined to L and R.

```plot
{"title": "FM stereo composite baseband (FDM of mono, pilot, stereo subcarrier)", "xLabel": "frequency (kHz)", "yLabel": "level", "xRange": [0, 60], "yRange": [0, 1.1], "functions": [{"expr": "(x < 15)*1", "label": "L+R (mono)", "color": "#2563eb"}, {"expr": "(x > 22)*(x < 54)*0.7", "label": "L−R on 38 kHz subcarrier", "color": "#dc2626"}], "points": [{"x": 19, "y": 0.5, "label": "19 kHz pilot", "color": "#16a34a", "size": 7}, {"x": 38, "y": 0.85, "label": "38 kHz subcarrier", "color": "#dc2626", "size": 6}]}
```

That single chain — FDM, DSB-SC, pre-emphasis, FM, superheterodyne, PLL,
de-emphasis — is the whole course in one signal path.

**Next:** test what you've learned.
