# Input pipelines with tf.data

Real datasets do not fit in one tensor. **`tf.data.Dataset`** is
TensorFlow's answer: a description of a data stream, built by chaining
transformations, consumed batch by batch.

```python
import tensorflow as tf

dataset = tf.data.Dataset.from_tensor_slices((x_train, y_train))

train_ds = (
    dataset
    .shuffle(10_000)      # re-order examples every epoch
    .batch(64)            # mini-batches of 64
    .prefetch(tf.data.AUTOTUNE)  # prepare next batch while GPU trains
)

for batch_x, batch_y in train_ds:   # ready-made mini-batches
    ...

model.fit(train_ds, epochs=3)       # fit consumes datasets directly
```

The three everyday transformations:

- **`shuffle(buffer)`** - randomizes order each epoch so the model
  never learns the accidental order of the file.
- **`batch(n)`** - groups examples into mini-batches. Why batches?
  Memory (a million images do not fit at once) and better training (the
  slight noise of small batches helps generalization); 32-256 is the
  norm.
- **`prefetch(AUTOTUNE)`** - overlaps data preparation with training,
  so the accelerator never waits for input. This one line is the
  cheapest speedup in TensorFlow.

Per-example processing plugs in with **`map`**:

```python
def normalize(image, label):
    return tf.cast(image, tf.float32) / 255.0, label

train_ds = dataset.map(normalize).shuffle(10_000).batch(64).prefetch(
    tf.data.AUTOTUNE
)
```

The chain order matters: `map` before `batch` processes one example at
a time; `shuffle` before `batch` shuffles examples rather than whole
batches.

```mermaid
graph LR
    SRC["from tensor slices"] --> MP["map per example transform"]
    MP --> SF["shuffle each epoch"]
    SF --> BT["batch 32 to 256"]
    BT --> PF["prefetch AUTOTUNE"]
    PF --> FIT["fit or manual loop consumes"]
```

Describe the stream once - map, shuffle, batch, prefetch - and both fit
and custom loops drink from it.
