# EKF localization & occupancy grids

Two practical engines power most real systems: the **Extended Kalman Filter** for
*tracking* a pose efficiently, and the **occupancy grid** for *building the map* the
robot localizes against.

**The Kalman filter (KF)** is the Bayes filter when the belief is a **Gaussian**
(mean $\mu$ + covariance $\Sigma$) and the models are **linear** with Gaussian
noise. Then the two Bayes steps have a beautiful **closed form** — no integrals,
just matrix algebra — and the KF is **provably optimal**:

- **Predict:** $\mu^- = A\mu + Bu$, $\;\Sigma^- = A\Sigma A^\top + Q$. (Move the
  mean; **grow** the covariance by process noise Q.)
- **Update:** compute the **Kalman gain** $K = \Sigma^- H^\top (H\Sigma^- H^\top +
  R)^{-1}$, then $\mu = \mu^- + K(z - H\mu^-)$, $\;\Sigma = (I - KH)\Sigma^-$.
  (Correct toward the measurement; **shrink** the covariance.) The gain K balances
  trust between the prediction and the sensor (noise R).

**Why the EXTENDED KF?** Robot motion ($\dot\theta = \omega$, sines and cosines) and
sensor models (range, bearing) are **nonlinear** — a plain KF doesn't apply. The
**EKF** handles this by **linearizing** the models each step with their **Jacobians**
(first-order Taylor expansion) around the current estimate, then applying the KF
equations. It's the workhorse of robot localization and **EKF-SLAM** (next course).

```
   GAUSSIAN belief:  N(mu, Sigma)
   predict ─► mu moves, Sigma GROWS  (motion adds uncertainty)
   update  ─► mu pulled toward z, Sigma SHRINKS  (measurement removes it)
   K (Kalman gain): how much to trust the sensor vs the prediction
```

**Strengths and limits.** The EKF is **fast and compact** (just a mean and a
covariance) — ideal for **position tracking**. But the Gaussian is **unimodal**: it
holds **one** hypothesis, so it **can't do global localization** or recover from a
big "kidnap" the way a histogram or particle filter can. And linearization errors
can make it **diverge** if the nonlinearity is strong or the initial guess is poor.

**Occupancy-grid mapping.** Where does the *map* come from? An **occupancy grid**
divides the environment into cells, each holding the **probability that the cell is
occupied** (obstacle) vs free. As the robot drives and scans (LiDAR/sonar), it
updates each cell from the ranges — typically in **log-odds**, which turns Bayesian
updates into simple **addition**:

$$ \ell_i \mathrel{+}= \text{inverse-sensor-model}(z, \text{cell } i) $$

- A beam that **passes through** a cell → that cell is likely **free** (subtract).
- A beam that **stops at** a cell → that cell is likely **occupied** (add).

Cells are assumed **independent**, so the whole map is just an array of log-odds,
updated cheaply scan by scan. The result is the **2-D map** (free / occupied /
unknown) that path planners (next course) search over and that localization matches
scans against.

```
  occupancy grid (■ occupied, · free, ? unknown):
   ■ ■ ■ ■ ■ ■
   ■ · · · · ■      built by ray-casting each LiDAR scan into cells:
   ■ · ? · · ■        through  -> free,  endpoint -> occupied
   ■ · · · R ■      R = robot
   ■ ■ ■ ■ ■ ■
```

Together these are the backbone of practical autonomy: the **EKF tracks the pose**
(efficiently, when you start localized), and the **occupancy grid is the map** it
moves and plans in. Their limitation — the single-hypothesis Gaussian — is exactly
what the **particle filter** overcomes next.
