# Random variables & the Gaussian

To reason about noisy quantities we model them as **random variables** — numbers
whose value we don't know exactly, described by a **probability distribution**. Two
numbers summarize a distribution and carry almost all the weight in estimation:

- The **mean** `μ` — the center of mass, our best single guess.
- The **variance** `σ²` (or its square root, the **standard deviation** `σ`) — the
  spread, i.e. how uncertain we are.

The star of the show is the **Gaussian** (normal) distribution:

$$ p(x) = \frac{1}{\sqrt{2\pi\sigma^2}} \, \exp\!\left(-\frac{(x-\mu)^2}{2\sigma^2}\right) $$

the familiar bell curve, centered at μ with width set by σ. In the multivariate case
the variance becomes a **covariance matrix** `Σ` (or `P`), whose diagonal holds each
variable's variance and whose off-diagonals capture **correlation** between them.

Drag the slider to see how σ controls the bell's width (larger σ → flatter, more
uncertain; smaller σ → sharp, confident):

```plot
{"title": "The Gaussian — drag σ: larger variance ⇒ wider, less certain", "xLabel": "x", "yLabel": "p(x) (unnormalised)", "xRange": [-6, 6], "yRange": [0, 1.05], "controls": [{"name": "s", "label": "std dev σ", "range": [0.4, 3], "step": 0.1, "value": 1}], "functions": [{"expr": "exp(-(x*x)/(2*s*s))", "label": "exp(−x²/2σ²)", "color": "#2563eb"}]}
```

**Why do Gaussians dominate estimation?** Several deep reasons converge:

- **The Central Limit Theorem.** A quantity perturbed by *many* small independent
  effects (the way real sensor noise arises) tends toward a Gaussian — so it's an
  honest model of measurement noise.
- **Closed under linear operations.** A linear function of a Gaussian is Gaussian; the
  **sum** of independent Gaussians is Gaussian (means add, variances add). This is
  what lets a filter stay Gaussian step after step.
- **Closed under multiplication.** The **product** of two Gaussians is (up to scale)
  another Gaussian — and that product is exactly how Bayes' rule **fuses** two pieces
  of Gaussian evidence. The fused mean is the **precision-weighted average** of the
  two means, where precision = 1/σ². This single fact is the seed of the Kalman gain.
- **Only two numbers.** A Gaussian is fully described by (μ, Σ). Propagating a belief
  reduces to propagating a mean and a covariance — cheap and exact for linear systems.

A worked taste of fusion: two independent measurements of the same quantity,
`z₁ ± σ₁` and `z₂ ± σ₂`, combine into

$$ \hat{x} = \frac{\sigma_2^2\,z_1 + \sigma_1^2\,z_2}{\sigma_1^2 + \sigma_2^2}, \qquad \frac{1}{\sigma^2} = \frac{1}{\sigma_1^2} + \frac{1}{\sigma_2^2} $$

Read it: each measurement is weighted by the **other's** variance (so the *more
certain* one dominates), and the **precisions add** — fusing evidence always makes you
*more* certain than either source alone. Notice the fused variance is smaller than
either σ₁² or σ₂². That formula *is* a one-shot Kalman update, and we'll meet it again
dressed in matrices.

The lesson to carry forward: **uncertainty is a first-class quantity**, the Gaussian
is the workhorse for representing it, and combining Gaussians by their precision is
the atom of optimal fusion. Next we estimate from a whole batch of data at once:
least squares.
