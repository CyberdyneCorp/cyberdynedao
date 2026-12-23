# Simulate a series RLC circuit's step response. Watch damping vs ringing.
# State: capacitor voltage vc, inductor current iL. Euler integration.
import numpy as np
import matplotlib.pyplot as plt

L = 1e-3        # 1 mH
C = 1e-6        # 1 uF  -> f0 = 1/(2 pi sqrt(LC)) ~ 5033 Hz
Vs = 1.0        # 1 V step input

f0 = 1/(2*np.pi*np.sqrt(L*C))
dt = 1e-7
t = np.arange(0, 1.5e-3, dt)

plt.figure(figsize=(8, 4))
for R, label, color in [(10, "R=10 (under-damped, rings)", "#dc2626"),
                        (60, "R=60 (near critical)", "#16a34a"),
                        (300, "R=300 (over-damped)", "#2563eb")]:
    vc = 0.0; iL = 0.0
    VC = np.zeros_like(t)
    for k in range(len(t)):
        # series RLC: Vs = iL*R + L*diL/dt + vc ; iL = C*dvc/dt
        diL = (Vs - iL*R - vc)/L
        dvc = iL/C
        iL += diL*dt
        vc += dvc*dt
        VC[k] = vc
    Q = (2*np.pi*f0*L)/R
    plt.plot(t*1e3, VC, color=color, label=f"{label}, Q={Q:.1f}")

plt.axhline(Vs, ls="--", color="#94a3b8")
plt.xlabel("time (ms)"); plt.ylabel("capacitor voltage (V)")
plt.title(f"Series RLC step response (f0 = {f0:.0f} Hz)")
plt.legend(); plt.grid(True); plt.show()

print(f"resonant frequency f0 = {f0:.0f} Hz")

# Try it yourself:
#   1. Lower R to 2 ohm: very high Q, long ringing.
#   2. The MATLAB way: use tf([1],[L C ...]) and step(), or lsim().
