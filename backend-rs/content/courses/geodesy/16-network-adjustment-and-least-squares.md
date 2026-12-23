# Network adjustment and least squares

A geodetic network has more measurements than strictly needed - extra
GNSS baselines, angles, distances and levelling that all constrain the same
station coordinates. These **redundant** observations never agree
perfectly. **Least-squares adjustment** finds the single most probable set
of coordinates and, just as importantly, tells you how good they are.

The principle: choose the unknowns that **minimise the sum of squared,
weighted residuals**. In matrix form this is the classic Gauss-Markov
solution:

```text
Linearised least-squares (Gauss-Markov) model:

  l = A x + v        l  = observations minus computed (misclosure)
                     A  = design matrix (partials of obs w.r.t. unknowns)
                     x  = corrections to the unknown coordinates
                     v  = residuals
                     P  = weight matrix = sigma0^2 * Cov^-1

  Normal equations:  (A^T P A) x = A^T P l
  Solution:          x = (A^T P A)^-1 A^T P l
  Cofactor of x:     Qxx = (A^T P A)^-1   -> covariance sigma0^2 * Qxx

  A posteriori variance of unit weight:
     sigma0^2 = (v^T P v) / (n - u)      n observations, u unknowns
```

What the adjustment buys you beyond a best-fit answer:

- **Weights** let precise observations (say GNSS) pull harder than rough
  ones; `P` encodes each observation's uncertainty.
- **Redundancy** `n - u` (degrees of freedom) enables **statistical
  testing** - a chi-square test on `sigma0^2`, and **data snooping** to
  flag individual outliers (blunders) by their standardised residuals.
- **Error ellipses** come straight from `Qxx`: the covariance of each
  station's coordinates, so you can report and visualise precision.

```mermaid
graph TD
    OBS["Redundant observations"] --> MODEL["Linearise l equals A x plus v"]
    MODEL --> NORMAL["Normal equations A T P A x"]
    NORMAL --> SOL["Solve for corrections x"]
    SOL --> QXX["Covariance Qxx and error ellipses"]
    SOL --> TEST["Chi square test and data snooping"]
    TEST --> BLUNDER["Flag outliers"]
```

Remember: least squares turns many imperfect, redundant measurements into
one best estimate **with** a rigorous statement of its precision - the
coordinates plus their covariance, outlier detection and error ellipses.
That is how a geodetic network becomes trustworthy.
