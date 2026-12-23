# Custom training loops

`fit` covers the standard cases; research tricks, unusual losses and
multi-model setups (like GANs) need the loop written out. Everything
from the previous lessons assembles into five steps - the same five as
every deep-learning framework:

```python
import tensorflow as tf

# tiny regression: learn y = 2x + 1 from noisy points
x = tf.reshape(tf.linspace(-1.0, 1.0, 100), [-1, 1])
y = 2 * x + 1 + 0.1 * tf.random.normal(x.shape)

model = tf.keras.Sequential([tf.keras.layers.Dense(1)])
loss_fn = tf.keras.losses.MeanSquaredError()
optimizer = tf.keras.optimizers.SGD(learning_rate=0.1)

for epoch in range(200):
    with tf.GradientTape() as tape:
        pred = model(x)               # 1. forward: predictions
        loss = loss_fn(y, pred)       # 2. loss: how wrong

    grads = tape.gradient(loss, model.trainable_variables)   # 3. gradients
    optimizer.apply_gradients(zip(grads, model.trainable_variables))  # 4. update
    # 5. repeat - and log loss.numpy() to watch it fall

w, b = model.layers[0].get_weights()
print(w, b)   # close to 2.0 and 1.0
```

Run it: the printed weight and bias converge to the true 2 and 1. A
model just *learned*, and you can see every moving part - this loop is
exactly what `fit` runs under the hood.

Details that matter:

- **`model.trainable_variables`** collects every weight from every
  layer - what you differentiate against and update.
- **No zero_grad here**: unlike PyTorch, each tape is fresh, so
  gradients never accumulate between steps by accident.
- **Speed**: decorate the step with `@tf.function` and TensorFlow
  compiles it to a graph - typically several times faster:

```python
@tf.function
def train_step(x, y):
    with tf.GradientTape() as tape:
        loss = loss_fn(y, model(x))
    grads = tape.gradient(loss, model.trainable_variables)
    optimizer.apply_gradients(zip(grads, model.trainable_variables))
    return loss
```

```mermaid
graph LR
    FW["1 forward inside tape"] --> LS["2 loss"]
    LS --> GR["3 tape gradient"]
    GR --> AP["4 apply gradients"]
    AP --> FW
    TF["tf function compiles step"] --> FW
```

Forward, loss, gradient, apply - fit turns this crank for you; now you
can turn it yourself when the recipe is not standard.
