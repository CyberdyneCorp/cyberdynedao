# The particle filter

The Kalman family — KF, EKF, UKF — all assume the belief is a single **Gaussian**. But
many real problems are **multi-modal**: a robot in a symmetric building could be in
several places at once; a tracked object might be "here *or* there." When the
distribution is non-Gaussian or multi-modal, we need a representation that can be **any
shape at all**. The **particle filter** (a *sequential Monte Carlo* method) provides it
by representing the belief with a **swarm of weighted samples — particles**.

Each particle is one hypothesis "the state is *here*," and its **weight** is "how
plausible." Together they approximate the full posterior; more particles cluster where
the state probably is. It's a direct, sampled implementation of the Bayes filter.

**The three-step loop:**

1. **Predict (sample the motion model).** Move every particle forward through the
   motion model, adding process noise — each particle takes its own noisy step. The
   cloud **spreads**, mirroring growing uncertainty.

2. **Update (weight by likelihood).** For each particle, score how well it explains the
   new measurement using the measurement likelihood — for Gaussian sensor noise,

   $$ w_i \;\propto\; \exp\!\left(-\frac{(z - h(x_i))^2}{2\sigma^2}\right) $$

   then normalize so the weights sum to 1. Particles consistent with the data get heavy
   weights; inconsistent ones get crushed. This is **importance sampling**.

3. **Resample.** Over time a few particles hog all the weight and the rest become
   useless — **degeneracy**. Resampling **draws a new set**, picking particles with
   probability ∝ their weight (so heavy particles spawn copies, light ones die), then
   resets weights to equal. The swarm **concentrates** on the plausible region.

```
 PREDICT  ●  ● ● ●  ●  ●     spread the cloud via the motion model
 UPDATE   ·  ● O ●  ·  ·     weight by measurement likelihood (O = heaviest)
 RESAMPLE    ●●●● ●          redraw ∝ weight: keep the good, drop the bad
```

**Degeneracy and resampling quality.** The **effective sample size**
`N_eff ≈ 1 / Σ wᵢ²` measures how many particles really "count"; when it drops too low,
resample. The naive multinomial draw adds variance, so practical filters use
**low-variance (systematic) resampling** — one random offset, then evenly spaced
pointers along the cumulative-weight line — which is cheaper and adds less noise (you'll
implement it deterministically in the lab). Resample *too* eagerly and you cause
**sample impoverishment** (all particles collapse to a few duplicates, losing
diversity); a little process noise and resampling only when `N_eff` is low keeps the
swarm healthy.

**Strengths and costs:**

```
 + handles ARBITRARY distributions: nonlinear, non-Gaussian, MULTI-MODAL
 + simple to implement; no Jacobians, no Gaussian assumption
 − cost grows with particle count; the curse of dimensionality
   (high-dimensional states need exponentially many particles)
 − must manage degeneracy / impoverishment (N_eff, resampling, jitter)
```

Particle filters shine in **robot localization** (Monte Carlo Localization recovers
from the "kidnapped robot" because multi-modal beliefs are natural), tracking, and
non-Gaussian problems — wherever a single bell curve simply can't describe where you
might be. The lab builds a 1-D localization particle filter end to end: predict, weight
by a Gaussian likelihood, and low-variance resample.
