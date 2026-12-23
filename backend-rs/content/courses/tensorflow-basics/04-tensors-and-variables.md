# Tensors and variables

Everything in TensorFlow is a tensor: inputs, weights, predictions, the
loss. TensorFlow splits them into two kinds - and the split matters:

- **`tf.constant`** - immutable values: your data, intermediate
  results. Operations never modify a tensor; they return new ones.
- **`tf.Variable`** - mutable state: the model's weights. Training
  updates variables in place with `assign` / `assign_sub`.

```python
import tensorflow as tf

a = tf.constant([[1.0, 2.0], [3.0, 4.0]])  # immutable data
z = tf.zeros([3, 4])                        # 3x4 of zeros
r = tf.random.normal([2, 3])                # random values
w = tf.Variable(tf.zeros([2, 2]))           # mutable weights
w.assign_add(tf.ones([2, 2]))               # in-place update
```

Every tensor has the attributes you will check constantly:

```python
a.shape    # TensorShape([2, 2]) - the dimensions
a.dtype    # tf.float32          - the number type
a.numpy()  # back to a NumPy array whenever you want to look
```

**Shape is everything.** Most TensorFlow bugs are shape bugs, and
`tf.reshape` is the daily tool:

```python
x = tf.range(12)                  # shape [12]
m = tf.reshape(x, [3, 4])         # shape [3, 4]
f = tf.reshape(m, [-1])           # back to [12]; -1 means "figure it out"
b = tf.expand_dims(m, axis=0)     # shape [1, 3, 4] - add a batch dim
```

**Operations** are elementwise by default, `@` (or `tf.matmul`) is
matrix multiplication, and **broadcasting** stretches compatible shapes
automatically:

```python
u = tf.constant([[1.0], [2.0], [3.0]])   # shape [3, 1]
v = tf.constant([10.0, 20.0])            # shape [2]
print(u + v)                              # shape [3, 2] - broadcast
w2 = tf.random.normal([4, 3]) @ tf.random.normal([3, 2])  # shape [4, 2]
```

Reductions collapse dimensions: `tf.reduce_sum(t)`,
`tf.reduce_mean(t, axis=0)`, `tf.argmax(t, axis=1)` - the `axis`
argument says which dimension disappears.

```mermaid
graph LR
    C["constant immutable data"] --> OPS["Elementwise ops and matmul"]
    V["Variable mutable weights"] --> OPS
    OPS --> BR["Broadcasting aligns shapes"]
    OPS --> RD["Reductions sum mean argmax"]
    SH["shape dtype numpy"] --> DBG["First stop when debugging"]
```

Constants for data, Variables for weights, and print .shape first when
anything breaks.
