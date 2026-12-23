# Fading & multipath

Multipath makes the received signal **vary** — sometimes wildly — over small
changes in position, time, or frequency. This variation is **fading**, and managing
it is the central challenge of mobile/wireless communication. It comes in layers:

**Large-scale vs small-scale:**

- **Path loss** — the average power decay with distance (Friis / two-ray / models,
  next course). The deterministic trend.
- **Shadowing (slow fading)** — slower variation (tens of metres) from **blockage**
  by buildings/terrain. Modeled as **log-normal** (Gaussian in dB) about the
  path-loss mean — you budget a **fade margin** (e.g. ~2σ) to cover it.
- **Multipath (fast fading)** — rapid, deep fluctuations over **fractions of a
  wavelength** as multipath components shift in and out of phase. Moving λ/2 can
  swing the signal **20–30 dB**.

**Statistical models for fast fading:**

- **Rayleigh fading** — **no** dominant line-of-sight; the sum of many random
  multipath components gives a Rayleigh-distributed envelope. The classic urban
  NLOS model; deep fades are common.
- **Rician fading** — a **dominant LOS** component plus multipath; less severe.
  Characterized by the **K-factor** (LOS power / scattered power); large K → nearly
  LOS, K → 0 → Rayleigh.

**Time and frequency dispersion** — two more multipath effects that shape system
design:

- **Delay spread** — paths of different lengths arrive at different **delays**,
  smearing symbols → **inter-symbol interference (ISI)**. The **coherence
  bandwidth** (∝ 1/delay-spread) is the frequency width over which the channel is
  "flat"; signals **wider** than it suffer **frequency-selective** fading (different
  frequencies fade differently) — which is exactly why **OFDM** splits a wide signal
  into many narrow flat sub-carriers (digital-comms track).
- **Doppler spread** — motion shifts frequencies (**Doppler**), causing **time-
  selective** fading; the **coherence time** (∝ 1/Doppler) is how long the channel
  stays stable. Fast motion → rapidly changing channel.

**Combating fading — diversity** (the key weapon): send/receive the signal over
**independent** channels so they don't all fade at once:

- **Spatial** (multiple antennas — MIMO, advanced course), **frequency** (spread
  spectrum/OFDM), **time** (interleaving + coding), **polarization** diversity.
- Plus **equalization**, **error-correcting codes**, and **adaptive** rate/power.

The mindset shift from free-space: the wireless channel is **random and time-
varying**, not a fixed pipe. Designs don't fight every fade — they use **margins**
(for shadowing) and **diversity + coding** (for multipath) to keep reliability high
despite a channel that can drop 20 dB without warning. This statistical view of the
channel underpins the link budgets and MIMO techniques that follow.
