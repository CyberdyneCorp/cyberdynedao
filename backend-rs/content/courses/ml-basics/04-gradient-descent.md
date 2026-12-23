# Gradient descent

The **gradient** is the slope of the cost surface — it points *uphill*. To
reduce cost we step in the **opposite** direction. For one weight:

$$ w \leftarrow w - \eta\,\frac{\partial J}{\partial w}. $$

$\eta$ (eta) is the **learning rate** — the step size. The derivative of our
parabola $J(w)=(w-2)^2$ is $J'(w)=2(w-2)$: positive to the right of the
minimum (step left), negative to the left (step right). Either way you roll
toward the bottom, taking smaller steps as the slope flattens. Watch the ball
descend:

```plot
{"title": "Gradient descent rolls downhill", "xLabel": "weight w", "yLabel": "cost J", "xRange": [-1, 5], "yRange": [0, 10], "animate": {"param": "t", "range": [0, 1], "label": "step"}, "functions": [{"expr": "(x - 2)^2 + 0.5", "label": "J(w)", "color": "#2563eb"}], "points": [{"xExpr": "2 - 2*exp(-3.5*t)", "yExpr": "4*exp(-7*t) + 0.5", "label": "w", "color": "#dc2626", "size": 8, "trail": true}]}
```

**Learning rate matters.** Too small → painfully slow. Too large → you
overshoot and can bounce or diverge. In higher dimensions the same rule
applies to every parameter at once: compute the gradient vector, step against
it, repeat. It scales to billions of parameters, which is why it powers all of
deep learning.
