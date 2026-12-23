# Loss, attenuation & dispersion

The ideal transmission line of the Basics course is **lossless**. Real lines lose
energy, and at multi-Gbps that loss is often the dominant problem — it rounds
edges, smears bits together, and **closes the eye**.

Two physical loss mechanisms grow with frequency:

- **Conductor loss (skin effect)** — at high frequency, current crowds into the
  surface of the conductor, shrinking the effective cross-section and raising
  resistance. It rises with **√f**.
- **Dielectric loss** — the insulating material (FR-4, etc.) absorbs energy as the
  field flips, characterised by the **loss tangent (tan δ)**. It rises roughly
  **linearly with f**, and dominates at the highest rates.

Because loss is **frequency-dependent**, a fast edge (which is made of many
frequencies) is distorted: the high-frequency components — the ones that make the
edge sharp — are attenuated **more** than the low ones. The result is
**dispersion**: the edge slows and spreads in time, so a bit's energy **smears
into the next bit** — **inter-symbol interference (ISI)**, the central enemy of
high-speed links.

```
sharp edge in  ──►  [lossy, dispersive channel]  ──►  rounded, spread edge out
```

Consequences and cures:

- **ISI closes the eye** (next lessons): adjacent bits interfere, making 1s and 0s
  harder to distinguish.
- **Lower-loss materials** (Megtron, Rogers vs FR-4) for long, fast channels.
- **Equalization** — deliberately boost the high frequencies to undo the channel's
  low-pass shaping (Advanced course): pre-emphasis/FFE at the transmitter, CTLE/DFE
  at the receiver.

The mental model upgrade: a real channel is a **frequency-dependent low-pass
filter**. SI at multi-Gbps becomes a question of **how much loss the channel has
at the signal's key frequencies**, and whether equalization can recover the eye.
You'll see the eye and ISI directly in a lab shortly.
