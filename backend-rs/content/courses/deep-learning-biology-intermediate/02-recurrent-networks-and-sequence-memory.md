
# Recurrent networks and sequence memory

A **recurrent neural network** (RNN) processes a sequence one element at a time,
maintaining a **hidden state** that carries information forward:

$$h_t=\sigma(W_x x_t + W_h h_{t-1} + b)$$

This makes RNNs natural for ordered biological data — nucleotide or amino-acid
sequences, time-course expression, or electrophysiology traces — where context
from earlier positions matters.

```mermaid
flowchart LR
  X1["x_t-1"] --> H1["h_t-1"]
  H1 --> H2["h_t"]
  X2["x_t"] --> H2
  H2 --> H3["h_t+1"]
  X3["x_t+1"] --> H3
```

Plain RNNs struggle with **long-range dependencies**: gradients shrink (or
explode) as they propagate back through many time steps. The **LSTM** and
**GRU** add gates that learn what to keep, forget and output, preserving signal
across long sequences — essential for proteins where distant residues interact.

The vanishing-gradient problem means influence of an early input decays with
distance, motivating gated memory:

```plot
{"title": "Vanishing gradient with sequence length", "xLabel": "steps back in time", "yLabel": "gradient magnitude", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "|gradient|", "color": "#dc2626"}]}
```

**Next:** attention, which lets a model look anywhere at once.
