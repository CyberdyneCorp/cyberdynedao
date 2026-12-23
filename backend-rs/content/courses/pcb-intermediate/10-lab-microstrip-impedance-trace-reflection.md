# Two parts:
#   (1) Compute microstrip characteristic impedance Z0 vs trace width and find
#       the width that gives 50 ohm on a given stackup.
#   (2) Simulate a step launched down a mismatched line and watch the reflection
#       bounce, using the lattice (bounce) summation.
import numpy as np
import matplotlib.pyplot as plt

# --- Part 1: microstrip Z0 (Wheeler/IPC approximation) ---
er = 4.3            # FR4 relative permittivity
h = 0.20            # dielectric height to the reference plane (mm)
t = 0.035           # copper thickness, 1 oz (mm)
w = np.linspace(0.10, 0.80, 300)        # trace width sweep (mm)

Z0 = 87/np.sqrt(er + 1.41) * np.log(5.98*h / (0.8*w + t))

# find the width closest to 50 ohm
idx = np.argmin(np.abs(Z0 - 50))
w50 = w[idx]
print(f"For h={h} mm FR4, 1 oz copper:")
print(f"  width for ~50 ohm = {w50:.3f} mm  (Z0 = {Z0[idx]:.1f} ohm)")

# --- Part 2: step reflections on a mismatched line ---
Z0_line = 50.0      # line impedance
Zs = 25.0           # source impedance (under-damped: Zs < Z0)
ZL = 1e9            # open-circuit load (receiver, high impedance)
Vsrc = 1.0          # 1 V step

gamma_s = (Zs - Z0_line) / (Zs + Z0_line)     # source reflection coeff
gamma_L = (ZL - Z0_line) / (ZL + Z0_line)     # load reflection coeff (~ +1)

tof = 0.5e-9        # one-way time of flight (line length / velocity)
tmax = 6e-9
dt = 1e-12
time = np.arange(0, tmax, dt)

# initial launched wave: divider between Zs and Z0
v_launch = Vsrc * Z0_line / (Zs + Z0_line)
vL = np.zeros_like(time)            # voltage seen at the receiver (load) end

# lattice diagram: each wave arrives at the load after odd multiples of tof
amp = v_launch
bounce = 0
arrival = tof
while arrival < tmax and abs(amp) > 1e-4:
    incident = amp
    reflected = gamma_L * incident
    vL[time >= arrival] += incident + reflected     # load sees incident+reflected
    amp = gamma_s * reflected                        # re-reflects off the source
    arrival += 2*tof
    bounce += 1

vfinal = Vsrc * ZL / (Zs + ZL)      # ~1 V dc final value

plt.figure(figsize=(8, 4.5))
plt.plot(time*1e9, vL, color="#dc2626", lw=2, label="receiver voltage")
plt.axhline(vfinal, ls="--", color="#94a3b8", label="settled value")
plt.xlabel("time (ns)"); plt.ylabel("voltage (V)")
plt.title(f"Reflections on a mismatched 50 ohm line (Zs={Zs:.0f} ohm, open load)")
plt.legend(); plt.grid(True); plt.show()

print(f"source reflection coeff = {gamma_s:+.2f}, load = {gamma_L:+.2f}")
print(f"first overshoot peak ~ {vL.max():.2f} V (settles to {vfinal:.2f} V)")

# Try it yourself:
#   1. Set Zs = 50: matched source, the ringing vanishes (series termination).
#   2. Set ZL = 50: matched load, also no ringing (parallel termination).
#   3. Raise h in Part 1: a wider trace is needed to hit 50 ohm.
