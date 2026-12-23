# Compute the reflection coefficient and VSWR of a complex load on a 50 ohm
# line, then trace how the input reflection rotates as we move down the line
# (the spiral you would see on a Smith chart).
import numpy as np
import matplotlib.pyplot as plt

Z0 = 50.0                          # line impedance (ohm)
ZL = 30.0 + 40.0j                  # complex load
f = 2.4e9                          # 2.4 GHz
c = 3e8
lam = c/f                          # wavelength

# Reflection at the load, and VSWR.
GammaL = (ZL - Z0)/(ZL + Z0)
VSWR = (1 + abs(GammaL))/(1 - abs(GammaL))
RL_dB = -20*np.log10(abs(GammaL))  # return loss
print(f"|GammaL| = {abs(GammaL):.3f}, angle = {np.degrees(np.angle(GammaL)):.1f} deg")
print(f"VSWR = {VSWR:.2f}, return loss = {RL_dB:.1f} dB")

# Move toward the generator: Gamma rotates clockwise, |Gamma| constant.
# Gamma(d) = GammaL * exp(-j 2 beta d), beta = 2 pi / lambda.
beta = 2*np.pi/lam
d = np.linspace(0, lam/2, 400)     # half a wavelength = one full turn
Gamma_d = GammaL*np.exp(-1j*2*beta*d)

# The constant-|Gamma| (VSWR) circle the trajectory rides on.
theta = np.linspace(0, 2*np.pi, 400)
circle = abs(GammaL)*np.exp(1j*theta)

plt.figure(figsize=(5.5, 5.5))
plt.plot(np.cos(theta), np.sin(theta), color="#94a3b8", label="|Gamma|=1 rim")
plt.plot(circle.real, circle.imag, "--", color="#2563eb", label=f"VSWR={VSWR:.1f} circle")
plt.plot(Gamma_d.real, Gamma_d.imag, color="#dc2626", lw=2, label="Gamma moving to source")
plt.plot([GammaL.real], [GammaL.imag], "o", color="#16a34a", label="load")
plt.plot([0], [0], "k+", label="match (center)")
plt.gca().set_aspect("equal")
plt.xlabel("Re(Gamma)"); plt.ylabel("Im(Gamma)")
plt.title("Reflection coefficient on the Smith plane")
plt.legend(loc="upper right", fontsize=8); plt.grid(True); plt.show()

# Sweep load resistance and show VSWR (matched at RL = Z0).
RL = np.linspace(5, 250, 300)
G = (RL - Z0)/(RL + Z0)
vswr = (1 + np.abs(G))/(1 - np.abs(G))
print(f"min VSWR {vswr.min():.2f} occurs at RL ~ {RL[np.argmin(vswr)]:.0f} ohm (= Z0)")

# Try it yourself:
#   1. Set ZL = 50 (matched): the red trajectory collapses to the center.
#   2. The MATLAB way: Gamma = (ZL-Z0)/(ZL+Z0); rotate with exp(-1j*2*beta*d).
