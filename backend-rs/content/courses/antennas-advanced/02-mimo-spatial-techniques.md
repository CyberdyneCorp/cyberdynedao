# MIMO & spatial techniques

**MIMO (Multiple-Input Multiple-Output)** uses **multiple antennas at both ends** of
a link and turns multipath — the enemy of the previous course — into an **asset**.
It's the single biggest reason modern Wi-Fi and cellular throughput has exploded.
Multipath provides **independent spatial channels**, and MIMO exploits them three
ways:

- **Spatial multiplexing (capacity).** With rich multipath, an M×N MIMO system can
  send **multiple independent data streams** simultaneously on the **same frequency**
  — the receiver separates them using the spatial signatures. Capacity scales with
  **min(M, N)** — e.g. 4×4 MIMO ≈ 4× the data rate, *for free* in spectrum. This is
  the headline 5G/Wi-Fi capacity gain.
- **Diversity (reliability).** Send the same data over multiple antennas/paths
  (e.g. **space-time codes** like Alamouti) so it's unlikely **all** fade at once,
  drastically cutting outage. Trades the capacity gain for robustness.
- **Beamforming / array gain (coverage).** Coherently combine antennas to focus
  energy (the array gain of the previous course), improving SNR and range.

The fundamental insight (Shannon meets antennas): in a scattering channel, capacity
grows **linearly with the number of antennas** (min of TX/RX), not just
logarithmically with power — so adding antennas beats adding power. Rich multipath
**increases** MIMO capacity (more independent channels); a pure LOS channel has
**rank 1** and gives multiplexing no benefit (only beamforming/diversity).

**Flavours and terms:**

- **SU-MIMO** (single user — multiple streams to one device) vs **MU-MIMO**
  (multi-user — simultaneous streams to *different* users via spatial separation;
  a base-station capacity multiplier).
- **Channel state information (CSI)** — the TX/RX must **estimate the channel**
  (via pilots) to separate/precode streams; MIMO lives or dies on good CSI.
- **Precoding** (e.g. zero-forcing, SVD-based) at the TX and **detection** (MMSE,
  ML) at the RX do the spatial math.

MIMO ties the whole track together: it's **antenna arrays + the random multipath
channel + signal processing**, combined to multiply capacity, reliability, **or**
coverage. Pushing the antenna count *way* up — **massive MIMO** — is the next leap,
and the foundation of 5G.
