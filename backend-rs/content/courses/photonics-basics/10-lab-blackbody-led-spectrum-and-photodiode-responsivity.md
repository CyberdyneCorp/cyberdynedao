# Plot three core optoelectronic curves over wavelength:
#   1. a blackbody (thermal source) spectrum,
#   2. an LED emission spectrum (a Gaussian-ish bump),
#   3. silicon photodiode responsivity (rises with lambda, cuts off ~1100 nm).
import numpy as np
import matplotlib.pyplot as plt

h = 6.626e-34
c = 3.0e8
kB = 1.381e-23
q = 1.602e-19

lam_nm = np.linspace(300, 1200, 900)     # wavelength axis in nm
lam = lam_nm * 1e-9                       # metres

# 1. Blackbody spectral radiance (Planck's law) at T = 3000 K (a warm bulb)
T = 3000.0
planck = (2*h*c**2) / (lam**5) / (np.exp(h*c/(lam*kB*T)) - 1.0)
planck_norm = planck / planck.max()       # normalize for plotting

# 2. LED spectrum: a narrow bump centered at 630 nm (red), ~25 nm wide
led_center = 630.0
led_width = 25.0
led = np.exp(-0.5*((lam_nm - led_center)/led_width)**2)

# 3. Silicon photodiode responsivity R = eta*q*lambda/(h*c), cutoff at 1100 nm
eta = 0.85
resp = eta*q*lam/(h*c)
resp = resp * (lam_nm < 1100)             # hard cutoff past silicon's band

peak_lam = lam_nm[np.argmax(planck)]
print(f"blackbody (3000 K) peaks near {peak_lam:.0f} nm")
print(f"silicon responsivity at 850 nm = {eta*q*850e-9/(h*c):.3f} A/W")
print(f"LED centered at {led_center:.0f} nm, FWHM ~ {2.355*led_width:.0f} nm")

fig, ax1 = plt.subplots(figsize=(8, 4.5))
ax1.plot(lam_nm, planck_norm, color="#f59e0b", label="blackbody 3000 K (norm.)")
ax1.plot(lam_nm, led, color="#dc2626", label="red LED spectrum")
ax1.set_xlabel("wavelength (nm)")
ax1.set_ylabel("normalized intensity")
ax1.grid(True)

ax2 = ax1.twinx()
ax2.plot(lam_nm, resp, color="#2563eb", lw=2, label="Si responsivity (A/W)")
ax2.set_ylabel("responsivity (A/W)")

lines1, labels1 = ax1.get_legend_handles_labels()
lines2, labels2 = ax2.get_legend_handles_labels()
ax1.legend(lines1 + lines2, labels1 + labels2, loc="upper right", fontsize=8)
plt.title("Optoelectronic spectra and detector responsivity")
plt.show()

# Try it yourself:
#   1. Raise T to 5800 K (the Sun): the blackbody peak shifts into the visible.
#   2. Move led_center to 850 nm (infrared) - past where the eye can see.
