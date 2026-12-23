# The Extended Kalman Filter (EKF)

The Kalman filter is exact — but only for **linear** systems. Reality is rarely
linear: a robot's heading enters its motion through sines and cosines; a radar measures
**range** `√(x²+y²)` and **bearing** `atan2(y,x)`, both nonlinear in position. The
**Extended Kalman Filter (EKF)** extends the KF to nonlinear models by **linearizing
them locally** at each step, and for decades it was *the* workhorse of navigation
(it flew on Apollo and runs in countless GPS/INS systems).

**The nonlinear model.** Replace the matrices `F` and `H` with nonlinear functions:

$$ x_t = f(x_{t-1}, u_t) + w, \qquad z_t = h(x_t) + v $$

`f` is the motion model, `h` the measurement model. The trouble: pushing a Gaussian
through a nonlinear function does **not** yield a Gaussian, so the exact Bayes update is
intractable. The EKF's answer: **approximate `f` and `h` by their tangent (first-order
Taylor) linearization** around the current estimate, then run the ordinary Kalman
equations on those local linear models.

**The Jacobians.** Linearizing means taking the matrix of partial derivatives —
the **Jacobian** — evaluated at the current state estimate:

$$ F = \left.\frac{\partial f}{\partial x}\right|_{\hat{x}}, \qquad H = \left.\frac{\partial h}{\partial x}\right|_{\hat{x}} $$

These play exactly the roles `F` and `H` did before, but they're **recomputed every
step** at the latest estimate (the linearization point moves with the filter).

**The EKF loop** — KF equations, with `f`/`h` for the means and the Jacobians for the
covariances:

```
 PREDICT:  x⁻ = f(x, u)              (nonlinear motion for the mean)
           P⁻ = F P Fᵀ + Q           (Jacobian F transforms the covariance)
 UPDATE:   y  = z − h(x⁻)            (innovation uses the nonlinear h)
           S  = H P⁻ Hᵀ + R
           K  = P⁻ Hᵀ S⁻¹
           x  = x⁻ + K y
           P  = (I − K H) P⁻
```

**Example — range to a beacon.** A robot at `(x, y)` measures its distance to a known
beacon at `(bx, by)`: `h(x) = √((x−bx)² + (y−by)²)`. Its Jacobian (a 1×2 row) is the
**unit vector from beacon to robot**:

$$ H = \left[\frac{x-b_x}{r}, \; \frac{y-b_y}{r}\right], \qquad r = \sqrt{(x-b_x)^2 + (y-b_y)^2} $$

— intuitive: a range measurement only constrains position *along the line of sight*,
which is exactly what that gradient encodes.

**Caveats — the EKF is an approximation, and it can bite:**

- **Linearization error.** If `f`/`h` are strongly nonlinear over the span of the
  uncertainty, the tangent is a poor fit and the filter can be **inconsistent** or
  **diverge**. Smaller uncertainty / milder nonlinearity → better.
- **The Jacobians must be derived** (by hand or autodiff) and be correct — a frequent
  source of bugs.
- **It's not optimal**, only a good local approximation — which motivates the
  derivative-free **Unscented** filter next.

Still, when nonlinearity is mild the EKF is cheap, fast, and excellent — which is why
it remains ubiquitous. You'll build the range-to-beacon EKF in the lab.
