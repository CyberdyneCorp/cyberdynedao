# The same net: PyTorch vs Keras

Side by side, the training step makes the philosophies clear.

**PyTorch — you write the loop (full control):**

```python
for xb, yb in train_loader:
    optimizer.zero_grad()
    loss = loss_fn(model(xb), yb)
    loss.backward()
    optimizer.step()
```

**Keras — the loop is one call (brevity):**

```python
model.fit(x_train, y_train, epochs=100, batch_size=32,
          validation_data=(x_val, y_val))
preds = model.predict(x_test)
```

**Which to use?** Both are excellent and converging in features.

- **PyTorch** dominates research and is the default for custom architectures —
  the explicit loop makes unusual training schemes natural.
- **Keras/TF** shines for fast standard models and has a mature production/serving
  story (TF Serving, TFLite for mobile/edge).

Learn one deeply and the other is a weekend. The concepts you built from
scratch in the Intermediate course — layers, activations, loss, backprop,
gradient descent — are exactly what both frameworks automate.
