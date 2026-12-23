# compile and fit — the Keras workflow

Keras packages the whole training procedure into two calls. **`compile`**
declares *how* to train; **`fit`** runs the loop:

```python
model.compile(
    optimizer=tf.keras.optimizers.Adam(learning_rate=1e-3),
    loss=tf.keras.losses.SparseCategoricalCrossentropy(from_logits=True),
    metrics=["accuracy"],
)

history = model.fit(
    x_train, y_train,
    epochs=3,
    batch_size=64,
    validation_split=0.1,     # hold out 10% to watch generalization
)
```

The three compile ingredients:

- **Optimizer** - how weights move. `Adam` with `lr=1e-3` is the
  standard starting point; `SGD` is the classic. Too high a learning
  rate and the loss explodes; too low and training crawls.
- **Loss** - what training minimizes.
  `SparseCategoricalCrossentropy(from_logits=True)` fits classification
  with integer labels and a logits-output model - **`from_logits=True`
  is the flag everyone forgets**, and forgetting it silently degrades
  training.
- **Metrics** - numbers reported for humans (accuracy), not optimized
  directly.

What `fit` does per epoch: shuffle, split into batches, and for each
batch run exactly the tape-gradient-apply cycle from the GradientTape
lesson - forward, loss, gradients, update - then report metrics on the
validation split.

`fit` returns a **`history`** object whose `history.history` dict holds
the loss and metrics per epoch - plot it, and watch for the classic
signature of **overfitting**: training accuracy climbing while
validation accuracy stalls or drops.

Evaluation and prediction are one-liners:

```python
model.evaluate(x_test, y_test)          # loss and metrics on unseen data
probs = tf.nn.softmax(model(x_new))     # predictions for new inputs
```

```mermaid
graph LR
    CP["compile optimizer loss metrics"] --> FT["fit epochs batches"]
    FT --> LP["Per batch forward loss grads update"]
    FT --> VAL["Validation split each epoch"]
    FT --> H["history losses and metrics"]
    H --> OV["Watch for overfitting"]
```

compile declares the recipe, fit turns the crank - and history tells
you whether it worked.
