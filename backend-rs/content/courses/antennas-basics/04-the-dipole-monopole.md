# The dipole & monopole

The **half-wave dipole** is the canonical antenna — simple, efficient, and the
reference against which others are measured (dBd). It's a straight conductor about
**λ/2** long, fed at the center.

**Why λ/2?** At half a wavelength the current distribution forms a **standing wave**
with a current **maximum at the center** (the feed) and **zeros at the ends** —
an efficient, resonant radiator. At resonance its input impedance is conveniently
near **73 Ω** (mostly radiation resistance, small reactance) — close to common feed
lines, so it matches well with minimal effort.

Its **radiation pattern**:

```
        z (dipole axis)
        │
   ╭────┼────╮         doughnut-shaped pattern:
  (     ●     )        - max radiation BROADSIDE (perpendicular to the wire)
   ╰────┼────╯         - NULLS along the wire axis (off the ends)
        │              - omnidirectional in the plane perpendicular to the wire
```

So a vertical dipole radiates equally in all **horizontal** directions (great for
broadcast/base stations) and nothing straight up/down. Its key numbers:
**HPBW ≈ 78°**, **directivity ≈ 1.64 (2.15 dBi)** — modest focusing, because the
doughnut is broad.

**The monopole** is "half a dipole": a **λ/4** vertical element over a **ground
plane**, which acts as a mirror to create the missing half by **image theory**. A
quarter-wave monopole over a perfect ground behaves like a dipole's upper half:
~**36 Ω** input impedance, and it radiates into the **upper hemisphere** (with the
ground plane as the reference). Monopoles are everywhere — car whip antennas,
the classic "rubber duck," and ground-plane-backed PCB antennas — because they're
half the size of a dipole and use the chassis/ground as the other half.

**Shortening & loading.** When λ/4 is still too big (low frequencies, small
devices), antennas are physically shortened and **loaded** (helical/meander
"rubber duck," loading coils) — recovering resonance at the cost of **bandwidth and
efficiency** (the small-antenna trade-off).

The dipole/monopole teach the core relationships you'll reuse: **length ↔
resonance ↔ impedance**, **current distribution ↔ pattern**, and the **broadside
doughnut** shape. They're also the **elements** that arrays combine to build high
gain (next course). You'll compute the half-wave dipole's exact pattern, HPBW, and
directivity next — and see the famous 2.15 dBi fall out.
