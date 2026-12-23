# Building models with Keras

A model is a function with learnable weights. The fastest way to build
one in TensorFlow is **`tf.keras.Sequential`** - a stack of layers,
data flowing top to bottom:

```python
import tensorflow as tf
from tensorflow.keras import layers

model = tf.keras.Sequential([
    layers.Flatten(input_shape=(28, 28)),      # 28x28 image -> 784 vector
    layers.Dense(128, activation="relu"),      # fully connected + ReLU
    layers.Dense(10),                          # 10 classes: raw logits
])

batch = tf.random.normal([32, 28, 28])          # 32 fake grayscale images
logits = model(batch)                           # shape [32, 10]
model.summary()                                 # layer-by-layer overview
```

What each piece is:

- **`layers.Dense(units)`** - a fully connected layer:
  `y = x @ W + b`, with `W` and `b` created as Variables for you.
- **`activation="relu"`** - the nonlinearity, attached right on the
  layer. Without nonlinearities, stacked Dense layers collapse into one
  linear layer; ReLU is what lets networks learn curves, not just
  lines.
- **The last layer outputs raw logits** - no softmax. The loss will
  handle that (next lesson), which is numerically safer.
- **`model(batch)` runs the forward pass**; the first dimension is
  always the **batch**.
- **`model.summary()`** prints every layer with its output shape and
  parameter count - the first tool for checking your architecture.

When a plain stack is not enough (multiple inputs, branches), the same
layers compose in **subclassing** style - declare layers in
`__init__`, wire them in `call` - the direct sibling of PyTorch's
`nn.Module`:

```python
class DigitClassifier(tf.keras.Model):
    def __init__(self):
        super().__init__()
        self.flatten = layers.Flatten()
        self.hidden = layers.Dense(128, activation="relu")
        self.out = layers.Dense(10)

    def call(self, x):
        return self.out(self.hidden(self.flatten(x)))
```

```mermaid
graph LR
    IN["Batch 32x28x28"] --> FL["Flatten to 32x784"]
    FL --> D1["Dense 128 ReLU"]
    D1 --> D2["Dense 10"]
    D2 --> LG["Logits 32x10"]
```

Sequential for stacks, subclassing for anything else - either way, it
is layers declared once and composed into a forward pass.
