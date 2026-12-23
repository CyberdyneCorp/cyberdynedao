# Why estimate? Noise, uncertainty & partial observability

A robot, a spacecraft, a phone, a self-driving car — none of them can ever directly
**see their own state**. They want to know where they are, how fast they're moving,
which way they're pointed. What they actually have is a stream of **noisy, partial,
indirect measurements** from imperfect sensors. **State estimation** is the
discipline of turning those measurements into the best possible guess of the hidden
**state**, together with an honest statement of **how uncertain** that guess is.

Three hard facts force us to estimate rather than simply read off the answer:

- **Noise.** Every sensor is corrupted by random error — thermal noise, vibration,
  quantization. A GPS fix jitters by metres; a gyro output trembles even when still.
  No single reading is the truth.
- **Partial observability.** You rarely measure the state you want. A wheel encoder
  measures rotation, not position; a camera measures pixels, not depth; a barometer
  measures pressure, not altitude. The state is **hidden behind** a measurement
  function.
- **Uncertainty.** Because of the above, the answer is never a single number — it's a
  **distribution**. Good estimators report not just a best guess (the **mean**) but a
  **covariance** that says how confident they are. An estimate without an uncertainty
  is dangerous: it tells a control system to trust a number it shouldn't.

The setup we'll use throughout: there's a true **state** `x` we cannot see, and we
collect **measurements** `z` related to it by a **measurement model**. We want the
estimate `x̂` (read "x-hat") that is, in a precise sense, **best** — and we want its
uncertainty so downstream decisions can weigh it correctly.

```
   hidden truth x ──►  sensor (model H + noise) ──►  measurement z
                                                       │
                            estimator  ◄───────────────┘
                                │
                                ▼
                    estimate  x̂  +  uncertainty (covariance P)
```

**Two regimes** organize the whole field. When you have a **batch** of data and want
one best fit, that's **least squares** (this course). When data arrives **one sample
at a time** and you want to update your estimate on the fly without re-processing
everything, that's **recursive estimation** — which culminates in the **Kalman
filter** (next course). Remarkably, the recursive form gives the *same* answer as the
batch form, just computed incrementally — a theme we'll make concrete.

**Fusion** is the payoff. When several sensors each see part of the truth — a GPS and
an accelerometer, a camera and a LIDAR — combining them yields an estimate **better
than any sensor alone**, because their errors are partly independent. The
mathematics of *how* to combine them optimally (weighting each by its reliability) is
exactly what we build here, starting from the humble idea that a measurement you
trust more should count for more.

The mindset shift: stop thinking of a sensor reading as **the answer**, and start
thinking of it as **evidence** that nudges a belief. Everything that follows —
weighting, recursion, the Kalman gain, Bayesian updates — is machinery for combining
evidence optimally. We begin with the language of uncertainty itself: the Gaussian.
