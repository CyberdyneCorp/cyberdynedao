# Tuning Q and R, and filter behaviour

The Kalman equations are fixed; what you actually *design* is the pair of covariances
**Q** (process noise) and **R** (measurement noise). They are the only real knobs, and
they encode a single judgement: **how much do I trust my motion model versus my
sensor?** Getting them right is most of the practical work of filtering.

**What each one means:**

- **R — measurement-noise covariance.** How noisy is the sensor? Often you can measure
  it directly: log a stationary sensor and compute the variance of its output. R is the
  most *physically grounded* parameter.
- **Q — process-noise covariance.** How wrong is the motion model? It accounts for
  unmodeled dynamics — accelerations you didn't model, wind, slip. Q is harder to pin
  down; it's effectively "how much reality deviates from `x = Fx`," and is usually
  **tuned**.

**Their ratio sets the gain**, hence the filter's whole personality. In scalar terms
`K = P⁻/(P⁻ + R)`, with `P⁻` driven up by `Q`:

```
 LARGE Q / small R  →  high gain  →  trust the SENSOR
    fast, responsive, tracks maneuvers — but noisy/jittery output
 small Q / LARGE R  →  low gain   →  trust the MODEL
    smooth, heavily filtered output — but laggy, slow to react,
    and DANGEROUS if the model is wrong (the filter ignores reality)
```

So tuning is a **responsiveness vs smoothness** trade-off, exactly like a low-pass
filter's cutoff — because a steady-state Kalman filter *is* one, with the bandwidth set
by the Q/R ratio.

**Failure modes to recognize:**

- **Too small Q** (over-confident model) → the filter becomes **over-confident**: `P`
  collapses, the gain goes to zero, and it **stops listening** to measurements. If the
  true state then maneuvers, the estimate **diverges** while *claiming* tiny
  uncertainty — the classic, dangerous KF failure. A floor on Q (or fading-memory)
  keeps it alive.
- **Too large Q** → the estimate is jittery and barely better than the raw sensor.
- **Wrong R** → mis-weighted fusion; an over-small R makes the filter chase noise.

**How to tune in practice:**

- Measure **R** from sensor data; start there.
- Set **Q** from physical reasoning (expected unmodeled acceleration × dt), then adjust.
- **Validate with the innovations** (next course's *consistency* idea): if the filter's
  assumptions are right, the innovation sequence `y = z − Hx⁻` should be **zero-mean,
  white** (uncorrelated), and have the covariance `S` the filter predicts. Innovations
  that are biased, correlated, or larger/smaller than `S` say Q/R are mistuned — a
  rigorous, data-driven way to tune rather than eyeballing.

The takeaway: the matrices `F, H` describe **physics**; `Q, R` describe **trust**. Most
real filter problems are not "wrong equations" but "wrong trust" — mistuned Q/R. Treat
them as the design surface, ground R in measurement, reason about Q, and check the
innovations. Next, a lightweight fusion scheme that captures the same trust trade-off
with almost no math: the complementary filter.
