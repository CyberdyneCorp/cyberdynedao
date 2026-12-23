# Backprop on the simplest model + a constrained QP — from scratch, no libraries.

# Data roughly following  y = 1.0*x + 0.8
xs = [0.0, 1.0, 2.0, 3.0, 4.0]
ys = [0.9, 1.7, 2.9, 3.8, 4.7]
n = 5

# 1) LINEAR REGRESSION by gradient descent (this IS backprop for a 1-neuron net).
#    Model: yhat = w*x + b.  Loss: mean squared error.
#    Backprop gradients:  dL/dw = mean(2*(yhat-y)*x),  dL/db = mean(2*(yhat-y))
w = 0.0
b = 0.0
lr = 0.05
for epoch in range(3000):
    gw = 0.0
    gb = 0.0
    for i in range(n):
        yhat = w * xs[i] + b          # forward pass
        err = yhat - ys[i]
        gw = gw + 2.0 * err * xs[i]   # backward pass (chain rule)
        gb = gb + 2.0 * err
    w = w - lr * (gw / n)             # gradient-descent step
    b = b - lr * (gb / n)
print("fitted line:  y =", round(w, 3), "* x +", round(b, 3))

# 2) EQUALITY-CONSTRAINED QP:  min x^2 + y^2  s.t.  x + y = c
#    Lagrange:  2x = lambda, 2y = lambda  ->  x = y ;  with x + y = c  ->  x = y = c/2.
c = 2.0
x = c / 2.0
y = c / 2.0
print("constrained QP optimum:  x =", x, " y =", y, " cost =", x * x + y * y)

# 3) Sanity-check the QP numerically with projected gradient descent.
#    Step downhill on x^2+y^2, then project back onto the line x+y=c each step.
px = 0.0
py = 0.0
step = 0.1
for it in range(500):
    px = px - step * 2.0 * px
    py = py - step * 2.0 * py
    drift = (px + py - c) / 2.0       # project onto x + y = c
    px = px - drift
    py = py - drift
print("projected-GD optimum:    x =", round(px, 4), " y =", round(py, 4))

# Try it:
#   - Raise lr toward 0.2: faster fit, but too high diverges.
#   - Change c: the QP optimum is always x = y = c/2.
#   - Replace the data and watch the fitted slope/intercept track it.
