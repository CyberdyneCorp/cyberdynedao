# Simulate a half-wave rectifier feeding a smoothing capacitor + load.
# Watch the ripple shrink as you change C or R.
import numpy as np
import matplotlib.pyplot as plt

fs = 20000                      # sim sample rate
t = np.arange(0, 0.06, 1/fs)    # 60 ms (a few mains cycles)
f_mains = 50                    # 50 Hz
Vpk = 10.0                      # peak input voltage
Vd = 0.7                        # diode drop
R = 1000.0                      # load resistance
C = 100e-6                      # smoothing capacitor

vin = Vpk*np.sin(2*np.pi*f_mains*t)
vout = np.zeros_like(t)
vc = 0.0
dt = 1/fs
for k in range(len(t)):
    if vin[k] - Vd > vc:        # diode conducts: cap follows the peak
        vc = vin[k] - Vd
    else:                       # diode blocks: cap discharges into R
        vc = vc - vc*dt/(R*C)
    vout[k] = vc

ripple = vout[t > 0.02].max() - vout[t > 0.02].min()

plt.figure(figsize=(8, 4))
plt.plot(t*1e3, vin, color="#94a3b8", label="Vin (AC)")
plt.plot(t*1e3, vout, color="#dc2626", lw=2, label="Vout (rectified + smoothed)")
plt.xlabel("time (ms)"); plt.ylabel("voltage (V)")
plt.title(f"Half-wave rectifier: ripple ~ {ripple:.2f} V")
plt.legend(); plt.grid(True); plt.show()

print(f"smoothed output ~ {vout[t>0.02].mean():.2f} V,  ripple ~ {ripple:.2f} V")

# Try it yourself:
#   1. Raise C to 1000e-6: ripple shrinks (bigger reservoir).
#   2. Drop R to 100: more load current drains the cap faster -> more ripple.
