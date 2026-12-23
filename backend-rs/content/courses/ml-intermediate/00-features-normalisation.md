# Features & normalisation

Models learn from **features** — the numeric columns you feed them. Two habits
make or break a project:

**Scale your features.** If one feature ranges 0–1 and another 0–100000,
distance- and gradient-based methods are dominated by the large one.
Standardise each feature to zero mean and unit variance:

$$ x' = \frac{x - \mu}{\sigma}. $$

**Encode categories.** Turn "red/green/blue" into numbers a model can use —
usually **one-hot** columns, not a single 1/2/3 (which would imply a false
ordering).

**Never leak the test set.** Compute $\mu$ and $\sigma$ on the *training* data
only, then apply them to validation and test. Fitting the scaler on all the
data lets information about the test set sneak into training — a subtle but
common bug that inflates your scores.

Good features beat fancy models more often than people expect. Time spent on
clean, well-scaled, well-encoded inputs pays off everywhere downstream.
