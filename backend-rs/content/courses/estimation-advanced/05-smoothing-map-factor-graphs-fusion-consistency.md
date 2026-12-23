# Smoothing (MAP / factor graphs), fusion & consistency

Three threads tie the whole track together: estimating over a **whole trajectory** (not
just the latest state), **fusing many sensors**, and **checking** that an estimator is
actually telling the truth about its own uncertainty.

**Filtering vs smoothing.** A filter estimates `x_t` from measurements **up to now** —
ideal for real-time control. A **smoother** estimates each `x_t` using **all** the data,
including the **future**, so later observations correct earlier states. Smoothing is
strictly more accurate (more evidence per state) but needs the data after the fact —
perfect for **offline** mapping, calibration, and trajectory reconstruction.

**The MAP / factor-graph view.** Modern estimation (especially SLAM) reframes the whole
trajectory as one big **optimization**: find the trajectory `X = (x₀, …, x_T)` that is
**most probable given all measurements** — the **Maximum A Posteriori (MAP)** estimate:

$$ \hat{X} = \arg\max_X \; p(X \mid Z) = \arg\min_X \sum_k \lVert r_k(X) \rVert^2_{\Sigma_k} $$

Because the noises are Gaussian, maximizing probability becomes **minimizing a sum of
squared, covariance-weighted residuals** — a giant **(weighted) nonlinear least
squares** problem (the Basics course, grown up). A **factor graph** is its natural
picture:

```
   (x₀)──■──(x₁)──■──(x₂)──■──(x₃)      ○ variable nodes  = states/poses
          │       │       │            ■ factor nodes    = constraints
          ◆       ◆       ◆               (motion ■, measurement ◆),
        measurement / landmark factors    each a squared residual term
```

Variable nodes are unknown states; **factor nodes are constraints** (a motion model
between consecutive states, a measurement tying a state to data/a landmark), each
contributing one weighted-squared-error term. Solving = least squares over the graph
(Gauss-Newton / Levenberg-Marquardt). The graph is **sparse** (each factor touches few
variables), and exploiting that sparsity (e.g. iSAM) makes huge SLAM problems tractable
and **incremental**. This is the backbone of modern SLAM (GTSAM, g2o, Ceres).

**Multi-sensor fusion.** With many sensors, two patterns recur. **Centralized**: stack
all measurements into one filter / one factor graph (optimal, but couples everything).
**Decentralized**: each sensor produces a local estimate, then combine them (modular,
robust, but must avoid **double-counting** shared information). Either way, two
practical must-dos: **time-synchronize** measurements (timestamps, interpolation — a
late or mis-stamped reading poisons the fusion) and **handle frames/calibration**
(extrinsics between sensors). Sensors with **complementary** error characteristics
(camera + IMU = visual-inertial, LIDAR + wheel odometry) fuse best — each covers the
other's blind spots, just as in the complementary filter.

**Consistency — does the filter believe the right amount?** An estimate is only useful
if its **covariance is honest**. A filter is **inconsistent** if it's
**over-confident** (P too small — it ignores data and diverges, the killer failure) or
under-confident (P too large — sluggish). Check it with the **innovations**:

- **NIS (Normalized Innovation Squared)**, `yᵀS⁻¹y`, tests the measurements: if the
  filter is consistent it follows a **chi-squared** distribution with `dim(z)` degrees
  of freedom; averaged over time it should sit inside the chi-squared confidence bounds.
  Persistently **above** → over-confident (R or P too small); **below** → pessimistic.
- **NEES (Normalized Estimation Error Squared)**, `(x−x̂)ᵀP⁻¹(x−x̂)`, needs ground truth
  (simulation) and tests the **state** error against `P` the same way.
- The innovation sequence should also be **zero-mean and white** (uncorrelated) — bias
  or correlation flags a wrong model or mistuned Q/R (the tuning hook from the
  Intermediate course).

The grand summary of the track: estimation is **recursive Bayesian inference** —
predict with a model, update with data, each weighted by trust. The Kalman filter
solves it exactly when linear-Gaussian; the EKF/UKF stretch it to nonlinear; the
particle filter abandons Gaussians for arbitrary beliefs; factor-graph smoothing
optimizes the whole trajectory at once. And across all of them, **consistency checks**
keep the reported uncertainty honest — because in estimation, *knowing how much you
don't know* is just as important as the estimate itself.
