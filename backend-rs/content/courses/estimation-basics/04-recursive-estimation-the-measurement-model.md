# Recursive estimation & the measurement model

Least squares is a **batch** method: it waits for all the data, then solves once. But
a robot gets measurements **one at a time, forever**. Re-solving the entire history on
every new sample is wasteful and eventually impossible. **Recursive estimation**
updates the current estimate using **only the new measurement and a compact summary**
of everything seen so far — and, beautifully, lands on the *same* answer as the batch
solution.

The clearest instance is the **running mean**. To average N numbers you could store
them all and divide. Recursively, keep just the current mean `x̂ₙ₋₁` and count, and fold
in each new sample `zₙ`:

$$ \hat{x}_n = \hat{x}_{n-1} + \frac{1}{n}\,\bigl(z_n - \hat{x}_{n-1}\bigr) $$

Look closely — this is the **shape of every filter we will build**:

```
 new estimate = old estimate  +  gain × ( measurement − prediction )
   x̂ₙ          =     x̂ₙ₋₁     +  Kₙ   × (    zₙ        −   x̂ₙ₋₁    )
                                  └────────────┬───────────────┘
                                          the "innovation":
                                       how surprising the new data is
```

The bracket is the **innovation** (or residual) — the part of the measurement the
estimate did **not** predict. The **gain** `Kₙ = 1/n` decides how much to trust that
surprise. Early on (`n` small) the gain is large and each sample moves the estimate a
lot; later it shrinks, so once you're confident, new data barely budges you. That
gain-shrinking-as-confidence-grows behaviour is the Kalman filter in miniature.

**Recursive *weighted* mean.** If samples have different reliabilities, weight by
precision (`wᵢ = 1/σᵢ²`) and track the **accumulated precision** `Wₙ = Σ wᵢ`:

$$ \hat{x}_n = \hat{x}_{n-1} + \frac{w_n}{W_n}\,\bigl(z_n - \hat{x}_{n-1}\bigr), \qquad \frac{1}{\sigma_n^2} = W_n $$

The gain `wₙ/Wₙ` is large when the *new* sample is precise relative to what you've
accumulated, and the estimate's variance `1/Wₙ` **shrinks monotonically** as precision
piles up — fusion always sharpens the belief. This is literally a scalar Kalman filter
for a constant state.

**The measurement model**, made general. Throughout estimation we relate the hidden
state to what a sensor reports by:

$$ z = H x + v, \qquad v \sim \mathcal{N}(0, R) $$

- `x` — the hidden state we want (position, velocity, …).
- `H` — the **observation matrix**: how the state maps into the measurement. It
  encodes *partial observability* — a position sensor has `H = [1\ 0]`, seeing
  position but **not** velocity. A row of zeros means a state component is invisible to
  that sensor.
- `v` — zero-mean noise with **covariance R**: how much to distrust the sensor. Big R →
  noisy sensor → small gain → the filter leans on its prediction instead.

When `H` is nonlinear (e.g. a range or bearing), we **linearize** it — the leap to the
Extended Kalman Filter (advanced course). For now, `z = Hx + v` plus the recursive
"estimate += gain × innovation" update are the two ideas the entire Kalman machinery is
built from. You'll implement the recursive weighted mean next and watch its variance
collapse as evidence accumulates.
