# TensorFlow / Keras fundamentals

> Read-along — TensorFlow isn't in the sandbox either. Install with
> `pip install tensorflow`.

Keras (TensorFlow's high-level API) trades some flexibility for brevity: you
declare the layers and call `.fit()`. The **Sequential** API stacks layers:

```python
import tensorflow as tf
from tensorflow import keras

model = keras.Sequential([
    keras.layers.Dense(16, activation="relu", input_shape=(4,)),
    keras.layers.Dense(3),                      # 3-class logits
])

model.compile(
    optimizer=keras.optimizers.Adam(1e-3),
    loss=keras.losses.SparseCategoricalCrossentropy(from_logits=True),
    metrics=["accuracy"],
)
```

For graphs that branch or merge, the **functional** API wires layers like
functions:

```python
inputs = keras.Input(shape=(4,))
h = keras.layers.Dense(16, activation="relu")(inputs)
outputs = keras.layers.Dense(3)(h)
model = keras.Model(inputs, outputs)
```

Same math as PyTorch — `Dense` = `Linear`, the loss is softmax + cross-entropy.
The difference is style: Keras hides the training loop.
