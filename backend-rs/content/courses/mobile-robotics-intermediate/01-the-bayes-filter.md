# The Bayes filter

The **Bayes filter** is the single recursive algorithm underneath *every*
localization method — histogram, Kalman, EKF, particle filter are all just
different ways of representing and computing the same two steps. Master it once and
the rest are implementations.

It maintains the **belief** $bel(x_t)$ — the probability distribution over the pose
at time t — and updates it **recursively** as new control $u_t$ and measurement
$z_t$ arrive. Each cycle has **two steps**:

**1. Prediction (motion update).** Apply the motion model to push the belief forward,
accounting for where each possible previous pose would have moved:

$$ \overline{bel}(x_t) = \int p(x_t \mid u_t, x_{t-1})\, bel(x_{t-1})\; dx_{t-1} $$

This is a **convolution** of the old belief with the motion's noise. It **spreads
out** (uncertainty grows) because motion is noisy. The bar $\overline{bel}$ marks
the *predicted* (pre-measurement) belief.

**2. Correction (measurement update).** Apply Bayes' rule: reweight the predicted
belief by how likely the actual measurement is at each pose:

$$ bel(x_t) = \eta\; p(z_t \mid x_t)\; \overline{bel}(x_t) $$

where $p(z_t \mid x_t)$ is the **measurement model** (sensor likelihood) and $\eta$
**normalizes** so the belief sums to 1. This **sharpens** the belief toward poses
consistent with the observation.

```
   bel(x_{t-1})  --PREDICT (move, blur)-->  bel-bar(x_t)
                                                │
                          measurement z_t  ──> CORRECT (sense, sharpen, normalize)
                                                │
                                                v
                                           bel(x_t)   --> next cycle
```

**Two assumptions make this tractable** (the **Markov assumption**):

- The **next state depends only on the current state and control** (not the full
  history) — so we carry only $bel(x_t)$, not every past pose.
- Measurements depend only on the **current state**.

These let the filter run in **constant memory and time per step**, recursively,
forever — it never stores the past, only the current belief.

**The recipe in words:** *predict* with the motion model (move and blur the
belief), then *correct* with the measurement model (reweight by sensor likelihood
and renormalize) — repeat. Predict, correct, predict, correct.

Why so many algorithms for one filter? Because the integral and the product are
**intractable in general** — the methods differ in how they **represent** the
belief:

- **Histogram / grid** — belief = probabilities over a **discrete grid** (exact but
  scales badly with dimensions). *Next lab.*
- **Kalman / EKF** — belief = a **Gaussian** (mean + covariance); elegant and fast
  for unimodal, near-linear problems. *Next lesson.*
- **Particle filter** — belief = a **set of samples**; flexible, multi-modal,
  handles global localization. *Later lab.*

Every one is the Bayes filter; they just trade exactness, speed, and the kinds of
belief shapes they can represent. You'll implement the discrete (histogram) Bayes
filter next.
