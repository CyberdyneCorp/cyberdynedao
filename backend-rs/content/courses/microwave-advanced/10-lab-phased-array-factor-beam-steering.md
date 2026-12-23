# Simulate an N-element uniform linear phased array. Plot the array factor and
# steer the beam by applying a progressive phase across the elements.
import numpy as np
import matplotlib.pyplot as plt

N = 8                              # number of elements
d_lam = 0.5                        # spacing in wavelengths (half-wave)
k = 2*np.pi                        # wavenumber * lambda (work in wavelengths)

theta = np.linspace(-np.pi/2, np.pi/2, 721)   # -90..90 deg from broadside
n = np.arange(N)

plt.figure(figsize=(8, 4.5))
for steer_deg, color in [(0, "#2563eb"), (30, "#16a34a"), (-45, "#dc2626")]:
    steer = np.deg2rad(steer_deg)
    # Progressive phase to point the beam at steer.
    beta = -k*d_lam*np.sin(steer)
    # Array factor = sum over elements of exp(j n (k d sin(theta) + beta)).
    psi = k*d_lam*np.sin(theta) + beta
    AF = np.abs(np.sum(np.exp(1j*np.outer(n, psi)), axis=0))/N
    AF_dB = 20*np.log10(np.clip(AF, 1e-3, None))
    peak = np.degrees(theta[np.argmax(AF)])
    plt.plot(np.degrees(theta), AF_dB, color=color,
             label=f"steer {steer_deg} deg (peak at {peak:.0f} deg)")

# Uniform-array first-sidelobe level is about -13 dB; mark it.
plt.axhline(-13.0, ls="--", color="#94a3b8", label="-13 dB (uniform sidelobe)")
plt.ylim(-40, 2); plt.xlabel("angle from broadside (degrees)")
plt.ylabel("|AF| (dB)"); plt.title(f"{N}-element phased array: beam steering")
plt.legend(fontsize=8); plt.grid(True); plt.show()

# Half-power beamwidth of the broadside beam.
steer = 0.0
psi = k*d_lam*np.sin(theta)
AF = np.abs(np.sum(np.exp(1j*np.outer(n, psi)), axis=0))/N
AF_dB = 20*np.log10(np.clip(AF, 1e-3, None))
above = np.degrees(theta[AF_dB > -3.0])
hpbw = above.max() - above.min()
print(f"N={N}, spacing={d_lam} lambda -> broadside HPBW ~ {hpbw:.1f} deg")
print("Steering shifts the main beam with NO moving parts (electronic scan).")

# Try it yourself:
#   1. Raise N to 16: the beam narrows (higher gain, finer steering).
#   2. Set d_lam = 0.9 and steer 45 deg: a grating lobe appears (spacing > lambda/2).
#   3. The MATLAB way: same outer-product sum; use 20*log10 and plot.
