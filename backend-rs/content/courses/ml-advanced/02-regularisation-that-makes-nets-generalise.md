# Regularisation

Deep nets have millions of parameters and overfit eagerly. The standard
toolkit:

- **Weight decay (L2)** — add $\lambda\lVert W\rVert^2$ to the loss so the
  optimiser prefers small weights and smoother functions.
- **Dropout** — during training, randomly zero a fraction of activations each
  step. The network can't rely on any single unit, so it learns redundant,
  robust features. Turned off at test time.
- **Batch / layer normalisation** — normalise activations inside the network,
  which stabilises and speeds up training and has a mild regularising effect.
  (BatchNorm uses the batch's statistics; LayerNorm uses each sample's — the
  latter is what Transformers use.)
- **Early stopping** — watch validation loss and stop when it turns upward.
- **Data augmentation** — flips, crops, noise: free extra training data that
  teaches invariances.

These are usually combined. A typical recipe: Adam + weight decay + dropout +
early stopping + augmentation. None of them change *what* the network can
represent — they steer training toward solutions that generalise.
