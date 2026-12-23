# Maximum likelihood estimation

**Maximum likelihood** picks the parameter that makes the observed data *most
probable*. Write the **likelihood** $L(\theta) = P(\text{data}\mid\theta)$, then
maximise it (usually its log, the **log-likelihood**, which turns products into
sums).

For a Normal with known variance, the likelihood of the mean $\mu$ given the data
peaks exactly at the sample mean $\bar x$ — drag the candidate mean and watch the
likelihood; the top is the MLE:

```plot
{"title": "Likelihood of the mean μ (peak = MLE = x̄)", "xLabel": "candidate mean μ", "yLabel": "likelihood", "xRange": [0, 6], "yRange": [0, 1.1], "controls": [{"name": "mu", "range": [0, 6], "value": 2, "label": "candidate μ"}], "functions": [{"expr": "exp(-3*(x-3.2)^2)", "label": "L(μ)", "color": "#2563eb"}], "points": [{"xExpr": "mu", "yExpr": "exp(-3*(mu-3.2)^2)", "color": "#dc2626", "size": 7}, {"x": 3.2, "y": 1, "label": "MLE x̄ = 3.2", "color": "#16a34a", "size": 6}]}
```

MLE underlies most fitted models: logistic regression, Gaussian fits, and — since
minimising **cross-entropy loss** is maximising likelihood — the training of
neural-network classifiers (see [[backpropagation]]).

**Next:** the Bayesian alternative.
