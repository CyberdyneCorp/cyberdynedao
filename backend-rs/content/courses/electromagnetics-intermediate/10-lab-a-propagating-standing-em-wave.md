# Animate a travelling wave, then superpose a reflected copy to form a
# STANDING wave. Plot snapshots in time and the standing-wave envelope.
import numpy as np
import matplotlib.pyplot as plt

c = 3e8
f = 1e9                          # 1 GHz
lam = c/f                        # wavelength (~0.3 m)
k = 2*np.pi/lam                  # wavenumber
w = 2*np.pi*f                    # angular frequency

z = np.linspace(0, 2*lam, 600)   # two wavelengths of space

plt.figure(figsize=(9, 6))

# -- Top: a travelling wave at several instants (it marches to the right) --
plt.subplot(2, 1, 1)
for frac, color in [(0.0, "#2563eb"), (0.2, "#16a34a"), (0.4, "#dc2626")]:
    t = frac/f                   # a fraction of one period
    E = np.cos(k*z - w*t)
    plt.plot(z*100, E, color=color, label=f"t = {frac:.1f} T")
plt.title("Travelling wave: E(z,t) = cos(kz - wt) moves right")
plt.xlabel("position z (cm)"); plt.ylabel("E"); plt.legend(); plt.grid(True)

# -- Bottom: forward + reflected = STANDING wave (fixed nodes) --
plt.subplot(2, 1, 2)
for frac, color in [(0.0, "#2563eb"), (0.125, "#16a34a"), (0.25, "#dc2626")]:
    t = frac/f
    forward = np.cos(k*z - w*t)
    reflected = np.cos(k*z + w*t)     # equal wave going the other way
    standing = forward + reflected    # = 2 cos(kz) cos(wt)
    plt.plot(z*100, standing, color=color, label=f"t = {frac:.3f} T")
plt.plot(z*100, 2*np.cos(k*z), "--", color="#94a3b8", label="envelope")
plt.plot(z*100, -2*np.cos(k*z), "--", color="#94a3b8")
plt.title("Standing wave: forward + reflected (nodes stay put)")
plt.xlabel("position z (cm)"); plt.ylabel("E"); plt.legend(); plt.grid(True)

plt.tight_layout(); plt.show()

print(f"frequency = {f/1e9:.1f} GHz, wavelength = {lam*100:.1f} cm")
print(f"standing-wave nodes are spaced half a wavelength = {lam*50:.1f} cm apart")

# Try it yourself:
#   1. Make the reflected wave smaller (0.5*np.cos(...)): a partial standing wave.
#   2. The MATLAB way: build z with linspace, loop over t, plot/hold on.
