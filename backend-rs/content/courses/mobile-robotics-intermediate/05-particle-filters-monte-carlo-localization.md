# Particle filters & Monte-Carlo localization

The **particle filter** (a.k.a. **Monte-Carlo Localization, MCL**) is the Bayes
filter with the most flexible representation of all: the belief is a **cloud of
samples** ("particles"), each a candidate pose, with a weight. It's **multi-modal**
(solves global localization), handles **arbitrary nonlinear** motion/sensor models,
and is wonderfully intuitive — the modern default for robot localization.

**Each particle is a guess** $x^{[m]}$ at the pose; the **density of particles**
*is* the belief — many particles where the robot probably is, few where it probably
isn't. With M particles you approximate any distribution shape you like (no Gaussian
assumption). The cycle has **three steps**:

- **1. Predict (sample motion).** Move **every** particle through the motion model,
  adding random noise — each particle takes a slightly different noisy step. This
  spreads the cloud (uncertainty grows). *Replaces the Bayes prediction integral with
  sampling.*
- **2. Weight (measure).** For each particle, compute how well its pose **explains
  the actual measurement**: $w^{[m]} = p(z \mid x^{[m]})$. Particles consistent with
  the sensor get **high weight**; inconsistent ones get low weight. *This is the
  measurement update.*
- **3. Resample.** Draw a new set of M particles **with replacement**, in proportion
  to the weights. High-weight particles get **copied** (often several times);
  low-weight ones **die out**. The cloud **concentrates** where the evidence points,
  then the weights reset to uniform. *This focuses computation where it matters.*

```
 PREDICT          WEIGHT              RESAMPLE
  · ·  ·          · ·  ·             survivors cluster:
 ·  ·· ·   move  ·  ◉◉ ·   measure    ◉◉◉
 · ·  ··  noise  · ◉◉◉ ·  -> weights  ◉◉◉◉   (low-weight particles culled,
  ·· ·            ·· ·                 ◉◉      high-weight copied)
```

**Why resampling — and why "low-variance"?** Without resampling, after a few steps
nearly all weight lands on one particle and the rest are wasted (**degeneracy**).
Resampling fixes that, but **naive** resampling (M independent draws) adds variance
and can randomly kill good particles. **Low-variance (systematic) resampling** is the
standard fix: pick **one** random start $r \in [0, 1/M)$ and step through the
cumulative weights at even intervals $r, r+1/M, r+2/M, \dots$ — picking one particle
per slice. It's **O(M)**, uses a **single** random number, samples evenly, and is far
less noisy than independent draws. (Implemented in the next lab.)

**Strengths vs the EKF:**

```
 EKF             single Gaussian   fast, compact   unimodal; can't re-localize
 particle filter sample cloud      multi-modal,    cost ~ M particles;
                                   global, nonlinear   needs enough particles
```

**Practical knobs:** **more particles** → better accuracy but more compute (a real
trade-off); **adaptive** schemes (KLD-sampling) vary M with uncertainty — many
particles when lost, few when confident. A dash of **random particles** each step
guards against the **kidnapped-robot** problem and **particle deprivation**
(running out of particles near the truth). Garbage motion/sensor models break it, as
with any Bayes filter.

The particle filter is where the whole course lands: the Bayes filter, represented
by samples, with prediction = sampling, correction = weighting, and resampling to
stay efficient — giving robust **global** localization on real, nonlinear robots.
You'll implement one step, including low-variance resampling, next.
