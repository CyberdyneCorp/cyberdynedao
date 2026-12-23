# The eye diagram & jitter

The **eye diagram** is *the* picture of high-speed link health. You take a long
stream of bits and **overlay** every unit interval (UI) on top of each other,
triggered on the clock. The overlapping 1→0, 0→1, 1→1, 0→0 transitions trace out
an **"eye"** shape — and the size of the eye opening tells you, at a glance,
whether the receiver can reliably tell 1s from 0s.

```
voltage
   1 ─ \   ___   /      ← traces overlap; the open region in the
        \ /   \ /         middle is the "eye"
   0 ─  / \___/ \
        └── one unit interval (UI) ──┘
```

Two dimensions of the opening matter:

- **Vertical (voltage) eye opening** — the noise margin: how much amplitude
  separates a 1 from a 0 at the sampling instant. Closed by **loss/ISI**,
  crosstalk, and reflections.
- **Horizontal (timing) eye opening** — the timing margin: how much of the UI is
  "safe" to sample in. Closed by **jitter**.

**Jitter** is the deviation of edges from their ideal times — timing noise. It
decomposes into:

- **Random jitter (RJ)** — Gaussian, unbounded, from thermal noise; quoted as an
  RMS value and extrapolated to a **bit error rate** (e.g. ×14 for BER 1e-12).
- **Deterministic jitter (DJ)** — bounded, with a cause: **ISI** (data-dependent),
  **duty-cycle distortion**, periodic jitter (coupling from a clock/supply).

The receiver samples near the **centre** of the eye; an error occurs when noise +
jitter pushes a bit across the decision boundary at the sampling point. So the eye
opening **is** the margin, and SI sign-off is largely about **keeping the eye open
enough** for the target **BER** (often 1e-12 or 1e-15) — using a **bathtub curve**
(BER vs sampling position) to quantify the horizontal margin.

The eye unifies everything in this track: reflections, loss/ISI, crosstalk, and
jitter **all close the eye**, and equalization (next course) **opens it back up**.
You'll generate an eye diagram and a BER estimate from a noisy bit stream next.
