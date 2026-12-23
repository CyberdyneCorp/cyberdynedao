# Massive MIMO & beamforming

**Massive MIMO** takes MIMO to the extreme: a base station with **tens to
hundreds** of antennas. With so many elements, two things become possible.

**Beamforming.** By adjusting the **phase** of the signal at each antenna, the
array makes the wavefronts add up constructively toward one user and cancel
elsewhere — steering a focused **beam** instead of broadcasting everywhere. This
raises the target's SNR and slashes interference to others. The narrower beam also
recovers the range lost at high frequencies, which is why beamforming is essential
for mmWave.

```mermaid
flowchart LR
  subgraph Array["antenna array (phase-steered)"]
    A1["el 1: φ1"]
    A2["el 2: φ2"]
    A3["el 3: φ3"]
    A4["el N: φN"]
  end
  A1 --> B["constructive sum → focused beam"]
  A2 --> B
  A3 --> B
  A4 --> B
  B --> U["user (high SNR)"]
  B -.->|nulls| I["other users (low interference)"]
```

**Spatial multiplexing of many users (MU-MIMO).** With far more antennas than
served users, the base station gives each user their own beam and serves dozens
simultaneously on the same time/frequency — a huge capacity multiplier.

Massive MIMO leans on **channel reciprocity** in TDD (uplink and downlink share
the band) to estimate the downlink channel from uplink pilots, avoiding crippling
feedback overhead. It is the headline capacity technology of 5G.

**Next:** the architecture that ties a 4G network together.
