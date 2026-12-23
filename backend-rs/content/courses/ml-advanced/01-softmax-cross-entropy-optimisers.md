# Softmax, cross-entropy & optimisers

**Softmax** turns a vector of scores (logits) into a probability distribution
over $K$ classes:

$$ \text{softmax}(z)_k = \frac{e^{z_k}}{\sum_{j} e^{z_j}}. $$

Paired with it, **cross-entropy** is the classification loss — the negative
log-probability the model assigns to the true class:

$$ L = -\sum_k y_k \log \hat{y}_k. $$

It punishes confident wrong answers brutally (log of a tiny number is hugely
negative), which is exactly the gradient signal you want.

**Optimisers** decide how to use the gradient:

- **SGD** — plain gradient descent on mini-batches.
- **Momentum** — accumulate a velocity so you power through flat regions and
  dampen zig-zags.
- **Adam** — per-parameter adaptive step sizes; the robust default.

The **learning rate** is still the most important knob. Too high diverges; too
low crawls. Schedules that decay it over time (or warm up then decay) are
standard:

```plot
{"title": "Learning-rate decay over training", "xLabel": "training step", "yLabel": "learning rate", "xRange": [0, 10], "yRange": [0, 1.1], "functions": [{"expr": "exp(-0.3*x)", "label": "exponential decay", "color": "#2563eb"}, {"expr": "1/(1 + 0.5*x)", "label": "1/t decay", "color": "#16a34a"}]}
```
