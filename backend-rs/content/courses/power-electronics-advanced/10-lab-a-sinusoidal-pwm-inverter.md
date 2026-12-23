# Build a sinusoidal-PWM (SPWM) inverter: compare a sine to a triangle carrier,
# generate the PWM, and low-pass filter it back into a sine.
import numpy as np
import matplotlib.pyplot as plt

fs = 400000                        # sim sample rate
t = np.arange(0, 0.04, 1/fs)       # 40 ms = two 50 Hz cycles
f_out = 50.0                       # desired output frequency
f_carrier = 2000.0                 # triangle carrier frequency
ma = 0.8                           # modulation index (sine amp / carrier amp)
Vdc = 1.0

ref = ma*np.sin(2*np.pi*f_out*t)                       # sine reference
carrier = 4*np.abs(((t*f_carrier) % 1.0) - 0.5) - 1    # triangle in [-1, 1]
pwm = np.where(ref > carrier, Vdc, -Vdc)               # the inverter output

# Low-pass filter (the load inductance / LC filter recovering the sine):
tau = 5e-4
y = np.zeros_like(t)
v = 0.0
dt = 1/fs
for k in range(len(t)):
    v += dt*(pwm[k] - v)/tau
    y[k] = v

fig, ax = plt.subplots(2, 1, figsize=(8, 5), sharex=True)
ax[0].plot(t*1e3, pwm, color="#94a3b8", alpha=0.6, label="SPWM output")
ax[0].plot(t*1e3, ref, color="#dc2626", lw=2, label="sine reference")
ax[0].legend(loc="upper right"); ax[0].set_ylabel("switched"); ax[0].grid(True)
ax[1].plot(t*1e3, y, color="#16a34a", lw=2, label="filtered output")
ax[1].legend(loc="upper right"); ax[1].set_ylabel("recovered sine")
ax[1].set_xlabel("time (ms)"); ax[1].grid(True)
plt.suptitle(f"SPWM inverter: {f_out:.0f} Hz from DC, ma={ma}"); plt.tight_layout(); plt.show()

print(f"output frequency = {f_out:.0f} Hz, modulation index = {ma}")
print(f"filtered amplitude ~ {y[len(y)//2:].max():.2f} (expect ~ ma = {ma})")

# Try it yourself:
#   1. Raise f_carrier to 8000 -> the filtered sine gets cleaner (fewer ripples).
#   2. Set ma = 1.2 (overmodulation) -> the peak flattens, adding distortion.
