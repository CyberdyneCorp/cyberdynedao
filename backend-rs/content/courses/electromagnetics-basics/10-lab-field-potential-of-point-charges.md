# Map the electric field and potential of a pair of point charges (a dipole).
# Plot equipotential contours and the field-line direction (quiver) on a grid.
import numpy as np
import matplotlib.pyplot as plt

k = 8.99e9                      # Coulomb constant

# Two charges: +Q on the left, -Q on the right (a dipole).
charges = [(+1e-9, -1.0, 0.0), (-1e-9, +1.0, 0.0)]   # (q, x, y)

# Grid over the region of interest.
gx = np.linspace(-3, 3, 60)
gy = np.linspace(-3, 3, 60)
X, Y = np.meshgrid(gx, gy)

V = np.zeros_like(X)
Ex = np.zeros_like(X)
Ey = np.zeros_like(X)

for q, cx, cy in charges:
    dx = X - cx
    dy = Y - cy
    r = np.sqrt(dx**2 + dy**2) + 1e-9      # avoid divide-by-zero
    V += k*q/r
    Ex += k*q*dx/r**3
    Ey += k*q*dy/r**3

# Normalize field arrows so direction is visible everywhere.
mag = np.sqrt(Ex**2 + Ey**2) + 1e-12
Ux = Ex/mag
Uy = Ey/mag

plt.figure(figsize=(7, 6))
levels = np.linspace(-15, 15, 31)
cs = plt.contour(X, Y, np.clip(V, -15, 15), levels=levels, cmap="coolwarm")
plt.quiver(X[::3, ::3], Y[::3, ::3], Ux[::3, ::3], Uy[::3, ::3],
           color="#334155", scale=30, width=0.003)
plt.plot(-1, 0, "o", color="#dc2626", markersize=12, label="+Q")
plt.plot(+1, 0, "o", color="#2563eb", markersize=12, label="-Q")
plt.gca().set_aspect("equal")
plt.title("Dipole: equipotential contours + field direction")
plt.xlabel("x"); plt.ylabel("y"); plt.legend(); plt.show()

# Field magnitude at the origin (midpoint) - should point from + to -.
print(f"|E| at origin ~ {mag[30, 30]:.2e} (relative units)")
print("Field lines run from the + charge to the - charge.")

# Try it yourself:
#   1. Make both charges +1e-9 (like charges): the field pushes outward, no dipole.
#   2. The MATLAB way: use meshgrid, then contour() and quiver() the same arrays.
