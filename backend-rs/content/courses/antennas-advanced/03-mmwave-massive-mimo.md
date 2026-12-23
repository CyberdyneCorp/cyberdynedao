# mmWave & massive MIMO

5G and beyond chase huge bandwidth at **millimeter-wave** frequencies (~24–100 GHz),
where spectrum is plentiful. But mmWave propagation is **brutal**, and the cure is
**massive MIMO** — and the two are deeply linked.

**Why mmWave is hard:**

- **Severe path loss** — FSPL ∝ f², so 28 GHz starts ~20+ dB worse than sub-6 GHz
  for the same gains.
- **Blockage** — short wavelengths are easily blocked by walls, foliage, even a
  **hand or a body**; mmWave is largely **LOS or strong-reflection** only.
- **Atmospheric/rain absorption** — oxygen (~60 GHz) and rain add loss; range is
  short (often < a few hundred metres).

**Why mmWave is also an opportunity:** tiny wavelengths mean **tiny antennas**, so
you can pack **hundreds** of elements into a small array — and that array provides
the **beamforming gain** that *overcomes* the path loss. The physics conspires
nicely: the same small λ that causes high path loss also enables a large-element-
count array in a small area.

**Massive MIMO** = base stations with a **very large number of antennas**
(64, 128, 256+):

- **Huge beamforming gain** — gain ≈ **10·log10(N)** dB, so 256 elements add ~24 dB,
  directly buying back mmWave path loss; the beamwidth narrows ~**1/N**, a pencil
  beam aimed at each user.
- **Massive MU-MIMO** — with so many antennas, the base station serves **many users
  simultaneously** on the same time/frequency via spatially-separated beams,
  multiplying capacity.
- **Channel hardening & favorable propagation** — with many antennas, fast fading
  **averages out** and users' channels become nearly **orthogonal**, simplifying
  scheduling and making simple **linear precoding** (MRT/ZF) near-optimal — a
  surprising statistical gift of large arrays.

**The hard parts:** mmWave + massive MIMO needs **beam management** (discovering and
**tracking** the narrow beam as users/blockers move — a beam-search problem),
**hybrid beamforming** (full digital is too power-hungry at these counts/bandwidths,
so analog sub-arrays + digital combining), **accurate CSI** for hundreds of
antennas, and dense **small-cell** deployment for coverage.

The synthesis of the whole track: **massive MIMO arrays of tiny mmWave elements,
electronically beamformed and tracked, serving many users at once** — turning the
harsh mmWave channel into multi-gigabit 5G. You'll quantify the array gain and
pencil-beamwidth that make it work next.
