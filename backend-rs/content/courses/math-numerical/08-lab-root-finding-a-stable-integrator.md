# Root-finding & ODE integration from scratch — no libraries.

# Solve f(x) = x^2 - 2 = 0   (root is sqrt(2) = 1.41421356...)

# 1) BISECTION: shrink a sign-changing bracket [a, b].
a = 1.0
b = 2.0
for it in range(50):
    mid = (a + b) / 2.0
    if (mid * mid - 2.0) > 0.0:
        b = mid
    else:
        a = mid
print("bisection root ~", round((a + b) / 2.0, 8))

# 2) NEWTON: x <- x - f(x)/f'(x),  f'(x) = 2x.  Quadratic convergence.
x = 2.0
for it in range(8):
    x = x - (x * x - 2.0) / (2.0 * x)
print("newton root    ~", round(x, 8), "in 8 steps")

# 3) EULER stability: integrate y' = -k y, y(0)=1 to t=2; true answer e^(-8).
#    Compare a safe step to one past the stability limit h = 2/k = 0.5.
k = 4.0
true = 2.718281828459045 ** (-8)
for h in [0.1, 0.4, 0.6]:
    y = 1.0
    steps = int(2.0 / h + 0.5)
    for s in range(steps):
        y = y + (-k * y) * h
    print("Euler h =", h, "-> y(2) ~", round(y, 4), " (true ~", round(true, 4), ")")
# h=0.6 gives k*h=2.4, so |1-kh|=1.4 > 1: the result oscillates and explodes.

# Try it:
#   - Newton reaches full precision in ~5 steps; bisection needs ~50.
#   - Drop h to 0.05 for an accurate, stable decay; raise it past 0.5 to see it blow up.
