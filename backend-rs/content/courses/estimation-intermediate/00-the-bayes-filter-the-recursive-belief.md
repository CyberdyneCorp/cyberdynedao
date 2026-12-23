# The Bayes filter — the recursive belief

Every recursive estimator — Kalman, EKF, particle filter — is a special case of one
master algorithm: the **Bayes filter**. It maintains a **belief**, a probability
distribution `bel(x)` over the state, and updates it as the world evolves and new
measurements arrive. Understand this loop once and you understand the family.

Two ingredients drive a dynamic system:

- A **motion (process) model** `p(xₜ | xₜ₋₁, uₜ)` — how the state evolves over one
  step given any control input `u`. (A car's next position depends on its speed.)
- A **measurement model** `p(zₜ | xₜ)` — how likely a sensor reading is, given a state.

The Bayes filter alternates **two steps** forever:

```
        ┌──────────────── PREDICT ─────────────────┐
 bel(xₜ₋₁) ──move via motion model──►  bel̄(xₜ)   (belief BEFORE the measurement)
        └────────────────────────────────────────┘
        ┌──────────────── UPDATE ──────────────────┐
   bel̄(xₜ) ──weight by measurement likelihood──►  bel(xₜ)  (belief AFTER)
        └────────────────────────────────────────┘
```

**Predict** (time update): push the belief forward through the motion model. The
state moves, and because motion is uncertain (the control isn't perfect, the world is
noisy), the belief **spreads out** — uncertainty *grows*:

$$ \overline{bel}(x_t) = \int p(x_t \mid x_{t-1}, u_t)\, bel(x_{t-1})\, dx_{t-1} $$

**Update** (measurement update): fold in the new measurement via **Bayes' rule**,
multiplying the predicted belief by the **likelihood** of the data and renormalizing.
The belief **sharpens** — uncertainty *shrinks* — toward states consistent with what
was observed:

$$ bel(x_t) = \eta\; p(z_t \mid x_t)\; \overline{bel}(x_t) $$

(`η` is just the normalizer that makes it a valid distribution.)

The rhythm is the heartbeat of estimation: **predict spreads, measure sharpens**,
predict spreads, measure sharpens. Without measurements the belief diffuses into
ignorance (dead-reckoning drift); without motion it would freeze. The two steps
balance a **model you trust** against **data you trust**.

Why does this matter? The integral in the predict step and the product in the update
step are, in general, **intractable** — you can't represent arbitrary distributions on
a computer. The whole zoo of filters is **different ways to make the Bayes filter
computable** by restricting the form of the belief:

- Assume everything **linear and Gaussian** → the integral and product have a
  **closed form** → the **Kalman filter** (next lesson). Just track (mean, covariance).
- Allow **nonlinear** models, linearize them → the **Extended/Unscented KF**.
- Represent the belief by **samples** → the **particle filter** (advanced course).

So the Bayes filter is the **theory**; the Kalman filter is its exact, efficient
solution in the friendly linear-Gaussian world — where "multiply two Gaussians" (from
the Basics course) becomes the update, and "sum of Gaussians" becomes the predict.
That is exactly what we derive next.
