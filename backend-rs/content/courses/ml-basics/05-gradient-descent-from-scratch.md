# Fit y = w x + b by gradient descent — no solver, just the update rule.
import numpy as np

x = np.array([1.0, 3.0, 5.0, 7.0, 9.0])
y = np.array([2.1, 3.9, 6.2, 7.8, 10.1])
n = len(x)

w, b = 0.0, 0.0      # start at zero
lr = 0.01            # learning rate (try 0.001 and 0.03 too)

for step in range(2001):
    y_hat = w * x + b
    err = y_hat - y
    # Gradients of MSE = mean(err^2):
    grad_w = (2.0 / n) * np.sum(err * x)
    grad_b = (2.0 / n) * np.sum(err)
    w = w - lr * grad_w
    b = b - lr * grad_b
    if step % 500 == 0:
        cost = np.mean(err * err)
        print("step", step, " w=", round(w, 3), " b=", round(b, 3), " cost=", round(cost, 4))

print("learned: y =", round(w, 3), "* x +", round(b, 3))
# Compare to the exact solution from the previous code lesson — they should match.
