# Cross-entropy & KL divergence

What if you compress (or predict) using a **model** $q$ when the truth is $p$?
You pay the **cross-entropy**:

$$H(p, q) = -\sum_x p(x)\,\log_2 q(x) = H(p) + D_{\mathrm{KL}}(p \,\|\, q).$$

The extra cost over the ideal $H(p)$ is the **Kullback–Leibler divergence**:

$$D_{\mathrm{KL}}(p \,\|\, q) = \sum_x p(x)\,\log\frac{p(x)}{q(x)} \;\ge\; 0,$$

zero only when $q = p$. It measures how many extra bits the wrong model wastes —
and it is **not symmetric**. Drag the model mean and watch $q$ drift from the
truth $p$:

```plot
{"title": "KL measures how far model q is from truth p", "xLabel": "x", "yLabel": "density", "xRange": [-6, 8], "yRange": [0, 0.5], "controls": [{"name": "mq", "range": [-2, 5], "value": 3, "label": "model mean μ_q"}], "functions": [{"expr": "exp(-(x-1)^2/2)/sqrt(2*pi)", "label": "truth p (μ=1)", "color": "#2563eb"}, {"expr": "exp(-(x-mq)^2/2)/sqrt(2*pi)", "label": "model q (μ=μ_q)", "color": "#dc2626"}]}
```

For these unit-variance Gaussians the divergence is $D_{\mathrm{KL}} = (\mu_p-\mu_q)^2/2$ — zero at a perfect match, growing as the model drifts:

```plot
{"title": "KL(p‖q) grows as the model drifts from the truth", "xLabel": "model mean μ_q", "yLabel": "KL (nats)", "xRange": [-3, 5], "yRange": [0, 8], "controls": [{"name": "mq", "range": [-3, 5], "value": 3, "label": "μ_q"}], "functions": [{"expr": "(1-x)^2/2", "label": "KL(p‖q)", "color": "#9333ea"}], "points": [{"xExpr": "mq", "yExpr": "(1-mq)^2/2", "color": "#dc2626", "size": 7}, {"x": 1, "y": 0, "label": "KL = 0 when q = p", "color": "#16a34a", "size": 6}]}
```

This is **why classifiers minimise cross-entropy loss**: minimising $H(p,q)$ over
the model $q$ is exactly minimising $D_{\mathrm{KL}}(p\|q)$, pulling the model
toward the data distribution. KL also drives variational inference and t-SNE.

**Next:** information through a noisy channel.
