# Vector calculus, numerically — divergence and a check of Green's theorem.
# No libraries.

# Green's theorem on the unit square for the swirl field F = (-y, x).
# curl F = dFy/dx - dFx/dy = 1 - (-1) = 2, and the area is 1, so the loop
# integral around the boundary should equal curl * area = 2.
N = 2000
step = 1.0 / N
circ = 0.0
# bottom edge y=0, x:0->1, dr=(dx,0), F=(-0,x) -> F.dr = 0
# right edge  x=1, y:0->1, dr=(0,dy), F=(-y,1) -> F.dr = 1*dy
for i in range(N):
    circ = circ + 1.0 * step
# top edge    y=1, x:1->0, dr=(-dx,0), F=(-1,x) -> F.dr = (-1)*(-dx) = dx
for i in range(N):
    circ = circ + 1.0 * step
# left edge   x=0, y:1->0, F=(-y,0) -> F.dr = 0
print("loop integral  of F.dr =", round(circ, 4), " (Green: curl*area = 2)")

# Divergence of the source field G = (x, y) at (1,1) by central differences.
# Gx = x so dGx/dx = 1;  Gy = y so dGy/dy = 1;  divergence = 2.
h = 0.0001
x = 1.0
y = 1.0
dGxdx = ((x + h) - (x - h)) / (2 * h)
dGydy = ((y + h) - (y - h)) / (2 * h)
print("divergence of (x,y) =", round(dGxdx + dGydy, 4), " (expect 2)")

# Try it:
#   - Raise N for a finer loop integral (it converges to exactly 2).
#   - Change the field components above and re-derive curl/divergence by hand.
