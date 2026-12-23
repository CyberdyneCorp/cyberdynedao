# Scaled dot-product self-attention in pure NumPy.
# softmax(Q K^T / sqrt(d)) V  — the heart of every Transformer.
import numpy as np

np.random.seed(0)

# A toy sequence: 3 tokens, each a 4-dimensional embedding.
tokens = np.array([
    [1.0, 0.0, 1.0, 0.0],
    [0.0, 2.0, 0.0, 2.0],
    [1.0, 1.0, 1.0, 1.0],
])
seq_len, d_model = tokens.shape
d_k = 4

# Learned projections (random here; trained in a real model).
Wq = np.random.randn(d_model, d_k)
Wk = np.random.randn(d_model, d_k)
Wv = np.random.randn(d_model, d_k)

Q = tokens.dot(Wq)
K = tokens.dot(Wk)
V = tokens.dot(Wv)

# scores -> scale -> row-wise softmax (inlined) -> weighted sum of values
scores = Q.dot(K.T) / np.sqrt(d_k)            # (seq, seq) relevance
scores = scores - scores.max(axis=1, keepdims=True)   # numerical stability
e = np.exp(scores)
weights = e / e.sum(axis=1, keepdims=True)    # each row sums to 1
output = weights.dot(V)                       # blended values

print("attention weights (rows sum to 1):")
print(np.round(weights, 3))
print("each weight row sums to:", np.round(weights.sum(axis=1), 3))
print("output shape:", output.shape, "(one context vector per token)")
print("output:")
print(np.round(output, 3))
