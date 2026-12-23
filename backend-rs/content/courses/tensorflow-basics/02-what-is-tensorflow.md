# What is TensorFlow?

TensorFlow is three things stacked on top of each other:

1. **A tensor library** - like NumPy, but every operation can also run
   on a GPU or TPU. A tensor is an n-dimensional array: a scalar, a
   vector, a matrix, a batch of images.
2. **An autodiff engine** - `tf.GradientTape` records the operations
   you perform and computes gradients through them. Gradients are what
   training uses to improve a model.
3. **Keras** (`tf.keras`) - the high-level toolkit of layers, losses,
   optimizers and the `fit` training workflow built on those two.

```python
import tensorflow as tf

x = tf.constant([1.0, 2.0, 3.0])
w = tf.Variable([0.5, 0.5, 0.5])

with tf.GradientTape() as tape:
    y = tf.reduce_sum(x * w)      # y = 3.0, recorded on the tape

grad = tape.gradient(y, w)        # dy/dw = x
print(grad)                       # tf.Tensor([1. 2. 3.], ...)
```

Since TensorFlow 2, code runs **eagerly**: operations execute
immediately, like NumPy, so ordinary `if` statements, loops and
`print()` work while you develop. When you need production speed, the
same code compiles to a graph with the **`@tf.function`** decorator -
develop eagerly, deploy compiled.

The other signature strength is the **ecosystem**: SavedModel exports
serve in TF Serving, run on phones via LiteRT (TensorFlow Lite), and in
the browser with TensorFlow.js.

```mermaid
graph TD
    T["Tensor library like NumPy"] --> A["GradientTape records operations"]
    A --> G["Gradients computed automatically"]
    T --> D["Same code on CPU GPU TPU"]
    A --> K["Keras layers losses fit"]
    K --> M["Trainable models"]
    M --> E["SavedModel to serving mobile browser"]
```

The one thing to remember: TensorFlow is NumPy with gradients and
accelerators, plus Keras on top - everything in this course is one of
those layers unfolding.
