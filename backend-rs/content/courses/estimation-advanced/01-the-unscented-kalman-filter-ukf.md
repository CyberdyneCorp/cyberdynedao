# The Unscented Kalman Filter (UKF)

The EKF linearizes by **differentiating** — it approximates a nonlinear *function* by
its tangent. The **Unscented Kalman Filter (UKF)** takes a smarter route, captured by a
memorable principle: *it is easier to approximate a probability distribution than an
arbitrary nonlinear function.* Instead of a Jacobian, it propagates a small, carefully
chosen set of **sample points** through the **exact** nonlinear function and rebuilds a
Gaussian from where they land. No derivatives required.

**Sigma points.** From the current mean `x` and covariance `P`, deterministically pick
`2n + 1` **sigma points** that exactly capture the distribution's mean and covariance —
the center point plus pairs spread symmetrically along the covariance ellipse's axes
(via a matrix square root of `P`):

$$ \mathcal{X}_0 = \hat{x}, \qquad \mathcal{X}_i = \hat{x} \pm \left(\sqrt{(n+\lambda)\,P}\right)_i $$

```
       sigma points placed on the covariance ellipse:
                    χ₂
                    ●
            χ₃ ●   (x̂)   ● χ₁       (center + symmetric pairs;
                    ●                  weights wᵢ recombine them)
                    χ₄
```

**The unscented transform** — the engine of the UKF:

1. **Pick** sigma points from `(x, P)`.
2. **Propagate** each one through the true nonlinear `f` (or `h`) — no linearization.
3. **Recombine** the transformed points with their weights into a new mean and
   covariance: `x' = Σ wᵢ f(χᵢ)`, and similarly for `P'`.

Slot the unscented transform into the predict (through `f`) and update (through `h`)
and you have the UKF — the same Bayes-filter skeleton, with sigma points where the EKF
had Jacobians.

**UKF vs EKF:**

```
 EKF: linearize via Jacobian (1st-order Taylor); needs derivatives;
      accurate only if nonlinearity is mild over the uncertainty span
 UKF: propagate sigma points through the EXACT function; derivative-FREE;
      captures the mean to 2nd/3rd order -> more accurate for strong nonlinearity
```

The UKF is typically **more accurate** (it captures curvature the EKF's tangent
misses), **derivative-free** (no error-prone Jacobians to hand-derive — great when `f`
is a complex simulator), and **comparable in cost** (O(n³), dominated by the matrix
square root, like the EKF's matrix ops). Its main subtleties are choosing the spread
parameters (`α, β, κ`) and keeping `P` positive-definite.

The UKF belongs to the broader family of **Gaussian/sigma-point filters** (with the
cubature Kalman filter a close relative). The mental model: **EKF approximates the
function; UKF approximates the distribution** — and approximating the distribution with
a few well-placed points usually wins. Both still assume the posterior is roughly
**Gaussian and unimodal**, though. When the truth is multi-modal or the nonlinearity is
severe, we abandon the Gaussian entirely and represent the belief with **particles** —
next.
