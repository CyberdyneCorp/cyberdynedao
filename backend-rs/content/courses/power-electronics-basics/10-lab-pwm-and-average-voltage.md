# Generate a PWM signal and recover its average with a low-pass filter.
# This is the heart of every buck converter. Edit the duty cycle and run.
import numpy as np
import matplotlib.pyplot as plt

fs = 200000                       # simulation sample rate
t = np.arange(0, 0.005, 1/fs)     # 5 ms
Vin = 12.0
fsw = 2000.0                      # switching frequency (Hz)
D = 0.35                          # duty cycle  <-- change me

# PWM: high for the first fraction D of each switching period.
pwm = Vin * (((t*fsw) % 1.0) < D)

# Low-pass filter (the LC filter's job, modeled as a first-order RC):
tau = 1e-4
y = np.zeros_like(t)
v = 0.0
dt = 1/fs
for k in range(len(t)):
    v += dt*(pwm[k] - v)/tau      # RC averaging
    y[k] = v

plt.figure(figsize=(8, 4))
plt.plot(t*1e3, pwm, color="#94a3b8", alpha=0.7, label="PWM output")
plt.plot(t*1e3, y, color="#16a34a", lw=2, label="filtered (average)")
plt.axhline(D*Vin, ls="--", color="#dc2626", label=f"D x Vin = {D*Vin:.1f} V")
plt.xlabel("time (ms)"); plt.ylabel("voltage (V)")
plt.title(f"PWM averaging: D={D}, fsw={fsw:.0f} Hz")
plt.legend(); plt.grid(True); plt.show()

print(f"target average D*Vin = {D*Vin:.2f} V,  measured = {y[-500:].mean():.2f} V")

# Try it yourself:
#   1. Set D = 0.75 -> the average rises to 9 V.
#   2. Raise fsw to 20000 -> the filtered output is smoother (less ripple).
