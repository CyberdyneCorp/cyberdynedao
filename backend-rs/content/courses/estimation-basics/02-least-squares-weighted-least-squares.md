# Least squares & weighted least squares

The oldest and most useful estimator is **least squares**: given many noisy
observations of a model, choose the parameters that make the model fit the data **as
closely as possible**, where "close" means minimizing the **sum of squared errors**.
Gauss invented it to track asteroids; today it underlies regression, calibration,
SLAM back-ends, and the Kalman filter itself.

Write the **linear measurement model** stacking all observations:

$$ z = H x + v $$

where `x` is the unknown parameter vector (e.g. a line's slope and intercept), each
row of the **measurement matrix** `H` maps `x` to one prediction, `z` is the stacked
measurements, and `v` is noise. We have **more equations than unknowns**
(over-determined), so no exact solution exists — instead we minimize the residual:

$$ J(x) = \sum_i (z_i - H_i x)^2 = \lVert z - Hx \rVert^2 $$

Setting the gradient to zero gives the famous **normal equations** and their solution:

$$ H^\top H\,\hat{x} = H^\top z \quad\Longrightarrow\quad \hat{x} = (H^\top H)^{-1} H^\top z $$

That matrix `(HᵀH)⁻¹Hᵀ` is the **pseudo-inverse**. Geometrically, least squares
**projects** the measurement vector onto the column space of `H` — the residual is
made orthogonal to every model direction, which is why no further reduction is
possible.

**A picture for a straight-line fit** `y = a + b·t`:

```
 y │        ●            each ● is a noisy sample (t_i, z_i);
   │     ●  ╱  ●         least squares slides the line to
   │   ● ╱●               minimise the total squared vertical
   │  ╱●   ●              gap (the residuals).
   │ ╱  ●
   └──────────────► t      rows of H are [1, t_i]; x = [a, b].
```

**Weighted least squares (WLS)** fixes a blind spot: plain LS trusts every
measurement equally, but some sensors are noisier than others. Weight each residual by
its reliability — ideally the **inverse of its noise variance** (`wᵢ = 1/σᵢ²`):

$$ \hat{x} = (H^\top W H)^{-1} H^\top W z, \qquad W = \operatorname{diag}(1/\sigma_i^2) $$

Now a precise measurement (small σ) pulls the fit harder than a sloppy one — exactly
the **precision-weighting** we saw fusing two Gaussians, generalized to many. When the
noise is zero-mean Gaussian, WLS is not just intuitive but **optimal**: it coincides
with the **maximum-likelihood** estimate (minimizing squared error = maximizing
Gaussian likelihood, because the log of a Gaussian *is* a negative quadratic). And if
you carry the noise covariance through, WLS even hands you the **covariance of the
estimate**, `(HᵀWH)⁻¹` — your uncertainty, for free.

The conceptual bridge to filtering: least squares answers "given **all** the data,
what's the best fit?" But data arrives over time, and re-solving the whole batch on
every new sample is wasteful. The next lesson shows how to get the *same* answer
**recursively**, one measurement at a time — the doorway to the Kalman filter. You'll
fit a line to noisy data in the lab that follows.
