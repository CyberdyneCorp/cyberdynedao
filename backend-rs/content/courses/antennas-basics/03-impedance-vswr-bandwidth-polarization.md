# Impedance, VSWR, bandwidth & polarization

Pattern and gain describe *where* energy goes; these parameters describe how
**efficiently** the antenna accepts energy from the line and the **orientation** of
the wave it launches.

**Input impedance & matching.** An antenna presents an **input impedance**
`Z_A = R_A + jX_A` to the feed line. For maximum power transfer it must **match**
the line (usually 50 Ω): a mismatch reflects power back (the **reflection
coefficient Γ** and **VSWR** from the Signal Integrity track — same physics). The
resistance has two parts: **radiation resistance R_r** (the "useful" part —
represents radiated power) and **loss resistance R_L** (heat). Antenna design and
**matching networks** bring Z_A to 50 Ω at the operating frequency.

- **Return loss / VSWR** — how good the match is. **VSWR ≤ 2:1** (return loss
  ≥ ~10 dB, ~11% reflected) is a common "well-matched" bar.

**Bandwidth.** The range of frequencies over which the antenna performs acceptably
(match, gain, pattern all within spec). A **resonant** antenna (dipole, patch) is
inherently **narrowband**; **broadband** antennas (log-periodic, spiral, horn,
Vivaldi) trade size/complexity for wide bandwidth. Bandwidth is quoted as a percent
of center frequency, or an absolute range.

**Efficiency (e).** The fraction of input power actually radiated:
`e = R_r / (R_r + R_L)`. Electrically **small** antennas (much smaller than λ, like
a phone's) have **low radiation resistance**, so loss resistance dominates and
efficiency suffers — a fundamental limit (Chu's limit) on tiny antennas. This is
why miniaturization is hard and why efficiency, not just gain, matters.

**Polarization** — the orientation of the wave's **electric field**:

- **Linear** (vertical or horizontal) — most common; **transmit and receive
  antennas must match orientation** or you suffer **polarization loss** (cross-
  polarized = up to total loss in theory; that's why you align antennas).
- **Circular** (RHCP/LHCP) — the E-field rotates; robust to orientation (great for
  satellites/GPS where the link geometry changes), but pairing opposite senses
  loses ~3 dB or more.

**The complete antenna spec** therefore combines: **pattern/gain** (where + how
focused), **impedance/VSWR/bandwidth** (how well it accepts power, over what
frequencies), **efficiency** (how much is radiated vs lost), and **polarization**
(field orientation). A real antenna choice balances all of these against size and
cost — e.g. a phone antenna sacrifices gain and efficiency for tiny size and
broad pattern, while a dish maximizes gain at the cost of size and narrow beam.
Next: the workhorse antenna that makes these concrete — the dipole.
