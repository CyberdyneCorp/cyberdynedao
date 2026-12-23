
# Neural networks and gradient descent

A **feedforward neural network** stacks affine maps and nonlinear activations:
$\mathbf{h} = \phi(\mathbf{W}\mathbf{x}+\mathbf{b})$, repeated across layers, to
approximate arbitrarily complex functions (the universal approximation theorem).
Parameters are learned by **gradient descent**: compute the loss gradient via
**backpropagation** and step downhill,

$$\boldsymbol{\theta} \leftarrow \boldsymbol{\theta} - \eta\,\nabla_{\boldsymbol{\theta}} L.$$

The learning rate $\eta$ is critical: too large diverges, too small crawls. A
well-tuned run shows the loss decaying smoothly toward a floor:

```plot
{"title": "Training loss vs iteration", "xLabel": "iteration (x100)", "yLabel": "loss", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x) + 0.05", "label": "loss decay", "color": "#2563eb"}]}
```

```python
import torch, torch.nn as nn

net = nn.Sequential(nn.Linear(d, 32), nn.Tanh(), nn.Linear(32, 1))
opt = torch.optim.Adam(net.parameters(), lr=1e-3)
loss_fn = nn.MSELoss()
for _ in range(2000):
    opt.zero_grad()
    loss = loss_fn(net(Xt), yt)
    loss.backward()        # backprop
    opt.step()
```

Use **tanh** or **ReLU** activations, **Adam** for optimisation, and watch the
validation loss for early stopping.

**Next:** using these models as surrogates for simulation.
