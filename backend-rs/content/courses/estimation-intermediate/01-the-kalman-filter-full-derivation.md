# The Kalman filter — full derivation

The **Kalman filter (KF)** is the Bayes filter made concrete for **linear systems with
Gaussian noise**. Because Gaussians are closed under the linear predict and the
multiplicative update, the belief stays Gaussian forever, so the filter only ever
tracks a **mean `x`** and a **covariance `P`**. It is the most-used estimator in
engineering — guidance, navigation, tracking, sensor fusion.

**The model.** A linear discrete-time system:

$$ x_t = F\,x_{t-1} + B\,u_t + w, \qquad w \sim \mathcal{N}(0, Q) $$
$$ z_t = H\,x_t + v, \qquad v \sim \mathcal{N}(0, R) $$

- `F` — **state-transition matrix** (the dynamics; e.g. position += velocity·dt).
- `B`, `u` — control input (optional).
- `Q` — **process-noise covariance**: how much we distrust the motion model.
- `H` — **measurement matrix**; `R` — **measurement-noise covariance**.

**PREDICT (time update)** — push the Gaussian through the dynamics. The mean follows
`F`; the covariance is transformed by `F` and **grows** by the process noise `Q`:

$$ \hat{x}^- = F\,\hat{x} + B\,u $$
$$ P^- = F\,P\,F^\top + Q $$

(The `FPFᵀ` is how a linear map transforms a covariance; `+ Q` is the spreading.)

**UPDATE (measurement update)** — fuse the measurement. First the **innovation** (the
surprise) and its covariance:

$$ y = z - H\,\hat{x}^- \qquad\text{(innovation)} $$
$$ S = H\,P^-\,H^\top + R \qquad\text{(innovation covariance)} $$

Then the star of the show, the **Kalman gain** — how much to trust the innovation:

$$ K = P^-\,H^\top\,S^{-1} = P^-\,H^\top\,(H\,P^-\,H^\top + R)^{-1} $$

and finally correct the mean and **shrink** the covariance:

$$ \hat{x} = \hat{x}^- + K\,y $$
$$ P = (I - K\,H)\,P^- $$

That's the entire filter — five lines, run in a loop:

```
 PREDICT:   x⁻ = F x ;            P⁻ = F P Fᵀ + Q          (belief spreads)
 UPDATE:    y  = z − H x⁻         (innovation: data minus prediction)
            S  = H P⁻ Hᵀ + R      (its covariance)
            K  = P⁻ Hᵀ S⁻¹        (Kalman gain)
            x  = x⁻ + K y         (correct the estimate)
            P  = (I − K H) P⁻     (belief sharpens)
```

**Read the gain.** `K` balances the predicted uncertainty `P⁻` against the measurement
noise `R`. In scalar form `K = P⁻ / (P⁻ + R)`:

- **Trustworthy sensor** (`R` small) → `K → 1` → snap the estimate to the measurement.
- **Noisy sensor** (`R` large) → `K → 0` → ignore the measurement, coast on the model.
- It's the **precision-weighted blend** from the Basics course (`σ₂²z₁+σ₁²z₂` over
  `σ₁²+σ₂²`), promoted to matrices. The KF is recursive weighted least squares.

**Why it's special.** Among *all* estimators (not just linear ones), for a
linear-Gaussian system the Kalman filter is the **optimal** estimator — it is
simultaneously the minimum-mean-square-error estimator, the maximum-likelihood
estimate, and the exact Bayes posterior. No method can do better given the same model.
It also runs in **constant memory and time per step**, which is why it flew Apollo and
runs in your phone's GPS. Next: how `Q` and `R` — the only real knobs — shape its
behaviour, and a lightweight cousin, the complementary filter. The standard predict/
update in **MATLAB**:

```matlab
% one Kalman step (constant-velocity, position measurement)
F = [1 dt; 0 1];  H = [1 0];
xpred = F*x;                  Ppred = F*P*F' + Q;     % PREDICT
y = z - H*xpred;              S = H*Ppred*H' + R;     % innovation
K = Ppred*H'*inv(S);                                  % Kalman gain
x = xpred + K*y;              P = (eye(2) - K*H)*Ppred;% UPDATE
disp('updated state estimate:'); disp(x)
```
