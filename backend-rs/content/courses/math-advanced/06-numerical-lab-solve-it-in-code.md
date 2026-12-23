# Two numerical workhorses of engineering math — from scratch, no libraries.

# 1) Solve an ODE with Euler's method:  dy/dt = r*y*(1 - y/K)  (logistic growth)
#    Step forward in tiny increments: y_next = y + (dy/dt)*dt
r = 1.0
K = 100.0
dt = 0.1
y = 1.0
t = 0.0
for step in range(60):              # integrate 6 seconds
    y = y + r * y * (1.0 - y / K) * dt
    t = t + dt
print("logistic population after", round(t, 1), "s:", round(y, 2), "(saturates at K =", K, ")")

# 2) Gradient descent: minimise f(x) = (x - 3)^2,  f'(x) = 2*(x - 3)
#    Step downhill: x_next = x - lr * f'(x)
x = 0.0
lr = 0.1
for step in range(50):
    grad = 2.0 * (x - 3.0)
    x = x - lr * grad
print("gradient descent found x =", round(x, 4), "(true minimum at 3)")

# 3) Numerical integral of sin(x) on [0, pi] via a Riemann sum  (exact answer = 2)
n = 200
a = 0.0
b = 3.141592653589793
total = 0.0
width = (b - a) / n
for i in range(n):
    xi = a + (i + 0.5) * width      # midpoint rule
    # sin without importing math: 7-term Taylor series is plenty on [0, pi]
    s = xi
    term = xi
    k = 1
    while k <= 6:
        term = -term * xi * xi / ((2 * k) * (2 * k + 1))
        s = s + term
        k = k + 1
    total = total + s * width
print("integral of sin on [0, pi] ~", round(total, 4), "(exact = 2)")

# Try it yourself:
#   - Raise lr toward 1.0: faster descent, but too high overshoots/diverges.
#   - Change K or r and watch the saturation level and speed move.
#   - Increase n for a more accurate integral; shrink dt for a better ODE.
