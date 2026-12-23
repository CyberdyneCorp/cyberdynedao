# Bayes' theorem & inference

**Bayes' theorem** flips a conditional probability — it tells you how to update a
belief when evidence arrives:

$$P(H \mid E) = \frac{P(E \mid H)\,P(H)}{P(E)} \;\;\propto\;\; \underbrace{P(E \mid H)}_{\text{likelihood}}\cdot\underbrace{P(H)}_{\text{prior}}.$$

**posterior ∝ likelihood × prior.** It's the engine behind spam filters, medical
diagnosis, fault detection and all of Bayesian machine learning.

## The base-rate trap (a medical test)

A test is 99% accurate; a disease affects 1% of people. You test positive — odds
you're sick? Not 99%. Of 10,000 people, 100 are sick (≈99 test positive) and
9,900 are healthy (≈99 *false* positives). So

$$P(\text{sick}\mid +) = \frac{99}{99 + 99} \approx 50\%.$$

Rare conditions make even good tests misleading — the **prior** dominates.

## Updating beliefs with data

Estimating a coin's bias (or a conversion rate): start from a flat prior and let
each observation reshape the **posterior**. Add heads and tails and watch the
belief sharpen and shift — exactly Bayesian A/B testing:

```plot
{"title": "Bayesian updating: posterior over a probability p", "xLabel": "p (probability of heads)", "yLabel": "belief density", "xRange": [0, 1], "yRange": [0, 4], "controls": [{"name": "h", "range": [0, 20], "value": 3, "step": 1, "label": "heads observed"}, {"name": "t", "range": [0, 20], "value": 1, "step": 1, "label": "tails observed"}], "functions": [{"expr": "x^h*(1-x)^t", "label": "posterior ∝ p^H (1−p)^T", "color": "#2563eb"}]}
```

With 0 observations it's flat (we know nothing); each head pushes the peak right,
each tail pushes it left, and more data makes it narrower (more certain).

**Next:** why the Normal keeps appearing — the CLT.
