# A 2-layer neural network in pure NumPy, trained on XOR by backprop.
# XOR is NOT linearly separable — a hidden layer is essential.
import numpy as np

np.random.seed(1)

# XOR: inputs and targets
X = np.array([[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]])
y = np.array([[0.0], [1.0], [1.0], [0.0]])

# Weights: 2 inputs -> 4 hidden -> 1 output
W1 = np.random.randn(2, 4)
b1 = np.zeros((1, 4))
W2 = np.random.randn(4, 1)
b2 = np.zeros((1, 1))
lr = 0.5

for epoch in range(4001):
    # ---- forward (sigmoid σ(z) = 1/(1+e^-z), inlined) ----
    z1 = X.dot(W1) + b1
    a1 = 1.0 / (1.0 + np.exp(-z1))
    y_hat = 1.0 / (1.0 + np.exp(-(a1.dot(W2) + b2)))

    # ---- backward (chain rule) ----
    d_out = (y_hat - y) * y_hat * (1.0 - y_hat)      # dL/dz_out
    dW2 = a1.T.dot(d_out)
    db2 = np.sum(d_out, axis=0, keepdims=True)
    d_hid = d_out.dot(W2.T) * a1 * (1.0 - a1)         # backprop into hidden
    dW1 = X.T.dot(d_hid)
    db1 = np.sum(d_hid, axis=0, keepdims=True)

    # ---- gradient-descent update ----
    W2 = W2 - lr * dW2
    b2 = b2 - lr * db2
    W1 = W1 - lr * dW1
    b1 = b1 - lr * db1

    if epoch % 1000 == 0:
        loss = np.mean((y_hat - y) ** 2)
        print("epoch", epoch, " loss", round(float(loss), 4))

print("predictions (want 0,1,1,0):")
print(np.round(y_hat.ravel(), 3))
