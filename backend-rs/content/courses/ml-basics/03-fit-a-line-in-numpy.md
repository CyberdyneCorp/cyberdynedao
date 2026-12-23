# Linear regression in NumPy — compute the cost, then solve it exactly.
# Press Run. Then change the data or the guess and run again.
import numpy as np

# Five (x, y) points that roughly follow y = 1.2 x + 0.8
x = np.array([1.0, 3.0, 5.0, 7.0, 9.0])
y = np.array([2.1, 3.9, 6.2, 7.8, 10.1])

# Mean squared error = mean((w*x + b - y)^2), computed inline for two guesses:
w, b = 0.5, 1.0
print("MSE at (w=0.5, b=1.0):", round(float(np.mean((w * x + b - y) ** 2)), 4))

w, b = 1.2, 0.8
print("MSE at (w=1.2, b=0.8):", round(float(np.mean((w * x + b - y) ** 2)), 4))

# The exact least-squares solution via the normal equation:
#   X = [x, 1],  theta = (X^T X)^-1 X^T y
X = np.column_stack([x, np.ones_like(x)])
theta = np.linalg.solve(X.T.dot(X), X.T.dot(y))
w_best, b_best = float(theta[0]), float(theta[1])
print("best fit: w =", round(w_best, 4), " b =", round(b_best, 4))
print("best MSE:", round(float(np.mean((w_best * x + b_best - y) ** 2)), 4))

# Try it: predict y at x = 11
print("prediction at x=11:", round(w_best * 11 + b_best, 2))
