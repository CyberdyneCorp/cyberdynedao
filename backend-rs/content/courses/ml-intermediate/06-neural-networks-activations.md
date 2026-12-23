# Neural networks & activations

A **neuron** computes a weighted sum of its inputs plus a bias, then applies a
non-linear **activation**: $a = g(w\cdot x + b)$. Stack neurons into **layers**
and layers into a **network**, and you can approximate astonishingly complex
functions.

The activation is what makes it powerful — without a non-linearity, stacking
layers just gives another linear map. The three classics:

```plot
{"title": "Activation functions", "xLabel": "z", "yLabel": "g(z)", "xRange": [-5, 5], "yRange": [-1.2, 2], "functions": [{"expr": "1/(1 + exp(-z))", "label": "sigmoid", "color": "#2563eb"}, {"expr": "tanh(z)", "label": "tanh", "color": "#16a34a"}, {"expr": "if(z > 0, z, 0)", "label": "ReLU", "color": "#dc2626"}]}
```

- **Sigmoid** → $(0,1)$, smooth, but saturates and kills gradients at the ends.
- **tanh** → $(-1,1)$, zero-centred, still saturates.
- **ReLU** = $\max(0, z)$ → cheap, doesn't saturate for $z>0$; the default for
  hidden layers in modern deep nets.

A network with one hidden layer of enough neurons is already a *universal
approximator*. The open question: given a target, how do we find the millions
of weights? That's **backpropagation**, next.
