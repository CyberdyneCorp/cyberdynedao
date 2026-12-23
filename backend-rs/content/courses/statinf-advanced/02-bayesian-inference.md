# Bayesian inference

Instead of a single estimate, **Bayesian inference** keeps a whole *distribution*
of belief and updates it with data:

$$\underbrace{P(\theta\mid\text{data})}_{\text{posterior}} \;\propto\; \underbrace{P(\text{data}\mid\theta)}_{\text{likelihood}}\;\underbrace{P(\theta)}_{\text{prior}}.$$

Start from a **prior** (what you believed before), multiply by the **likelihood**
(what the data says), get the **posterior** (updated belief). For estimating a
probability $p$ (a coin's bias, a conversion rate), observe heads and tails and
watch the posterior sharpen and shift:

```plot
{"title": "Bayesian updating: posterior over a probability p", "xLabel": "p", "yLabel": "belief density", "xRange": [0, 1], "yRange": [0, 4], "controls": [{"name": "h", "range": [0, 20], "value": 4, "step": 1, "label": "heads observed"}, {"name": "t", "range": [0, 20], "value": 2, "step": 1, "label": "tails observed"}], "functions": [{"expr": "x^h*(1-x)^t", "label": "posterior ∝ p^H (1−p)^T", "color": "#2563eb"}]}
```

A **credible interval** ("95% probability the rate is in here") is the Bayesian
analogue of a confidence interval — and the interpretation people *actually want*.
Bayesian methods shine with small data and prior knowledge, and power Bayesian
A/B testing and probabilistic ML.

**Next:** regression as inference.
