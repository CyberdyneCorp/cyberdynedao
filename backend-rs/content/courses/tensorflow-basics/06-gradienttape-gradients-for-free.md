# GradientTape — gradients for free

Training means adjusting weights to reduce a loss, and the adjustment
direction is the **gradient** - the derivative of the loss with respect
to each weight. Computing those by hand for millions of weights is
impossible; **`tf.GradientTape` does it automatically**.

Open a tape, compute the loss inside it, then ask the tape for
gradients:

```python
import tensorflow as tf

w = tf.Variable(2.0)
b = tf.Variable(1.0)
x = tf.constant(3.0)

with tf.GradientTape() as tape:
    y = w * x + b                  # y = 7.0, recorded
    loss = (y - 10.0) ** 2         # loss = 9.0

dw, db = tape.gradient(loss, [w, b])
print(dw)  # d loss / d w = 2 * (y - 10) * x = -18.0
print(db)  # d loss / d b = 2 * (y - 10)     = -6.0
```

The gradient tells us: increasing `w` a little would *decrease* the
loss (negative gradient), so training will push `w` up. That is
learning.

The rules that prevent the classic bugs:

- **Only what happens inside the `with` block is recorded.** Compute
  the loss inside the tape; use the gradients outside it.
- **Variables are watched automatically; constants are not.** To
  differentiate with respect to a plain tensor, call
  `tape.watch(tensor)` first.
- **A tape can be used once.** `tape.gradient(...)` releases its
  resources; call it a single time with a list of all the variables you
  need (or pass `persistent=True` when experimenting).
- **Applying the update** is one line with an optimizer:

```python
optimizer = tf.keras.optimizers.SGD(learning_rate=0.1)
optimizer.apply_gradients(zip([dw, db], [w, b]))
```

```mermaid
graph LR
    V["Variables watched by tape"] --> F["Forward pass inside with block"]
    F --> REC["Operations recorded"]
    REC --> GR["tape gradient loss vs weights"]
    GR --> AP["optimizer apply gradients"]
    AP --> V
```

Forward inside the tape, gradient from the tape, apply with the
optimizer - the manual heartbeat that fit() automates.
