# End to end — a digit classifier

Every piece from the course, assembled: train a classifier on MNIST
(28x28 handwritten digits), evaluate it, save it, load it back.

```python
import tensorflow as tf
from tensorflow.keras import layers

# 1. data: keras ships MNIST; normalize to [0, 1]
(x_train, y_train), (x_test, y_test) = tf.keras.datasets.mnist.load_data()
x_train, x_test = x_train / 255.0, x_test / 255.0

train_ds = (
    tf.data.Dataset.from_tensor_slices((x_train, y_train))
    .shuffle(60_000).batch(64).prefetch(tf.data.AUTOTUNE)
)

# 2. model
model = tf.keras.Sequential([
    layers.Flatten(input_shape=(28, 28)),
    layers.Dense(128, activation="relu"),
    layers.Dense(10),
])

# 3. recipe + training
model.compile(
    optimizer=tf.keras.optimizers.Adam(1e-3),
    loss=tf.keras.losses.SparseCategoricalCrossentropy(from_logits=True),
    metrics=["accuracy"],
)
model.fit(train_ds, epochs=3)

# 4. honest evaluation on unseen data
model.evaluate(x_test, y_test)   # ~97% accuracy

# 5. predictions for new images
logits = model(x_test[:5])
classes = tf.argmax(logits, axis=1)   # predicted digits
```

Three epochs reach roughly 97% accuracy on a laptop CPU in about a
minute - a genuinely working digit reader from ~25 lines.

The remaining practical skills:

**Saving and loading.** The native Keras format stores architecture,
weights and optimizer state in one file:

```python
model.save("digits.keras")                       # everything in one file
restored = tf.keras.models.load_model("digits.keras")
restored.evaluate(x_test, y_test)                # same accuracy
```

For deployment (TF Serving, LiteRT, TensorFlow.js), export a
**SavedModel** directory instead: `model.export("digits_savedmodel")`.

**Devices.** TensorFlow places operations on the GPU automatically when
one is visible - the same code runs unchanged on CPU and GPU. Check
what it found with `tf.config.list_physical_devices("GPU")`.

```mermaid
graph TD
    DATA["MNIST via tf data pipeline"] --> TRAIN["compile and fit 3 epochs"]
    MODEL["Sequential Flatten Dense"] --> TRAIN
    TRAIN --> EVAL["evaluate on test set"]
    EVAL --> SAVE["save digits keras"]
    SAVE --> LOAD["load model restores everything"]
    SAVE --> DEP["export SavedModel for serving"]
```

Tensors, tape, layers, compile, fit, data, save - one page of code, and
it is the same page at every scale.
