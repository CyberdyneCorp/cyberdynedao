# Simulate a single machine's transient response with the swing equation and an
# equal-area view, plus the steady-state load sharing of governor droop.
import numpy as np
import matplotlib.pyplot as plt

# --- Machine and system (per-unit) ---
H = 4.0                 # inertia constant (s)
ws = 2*np.pi*60         # synchronous speed (rad/s), 60 Hz
Pmax = 2.0              # peak electrical power Pe = Pmax sin(delta)
Pm = 1.0                # mechanical input power
D = 0.0                 # (no extra damping in this simple run)

delta0 = np.arcsin(Pm/Pmax)        # steady rotor angle (rad)

# Integrate the swing equation through a fault: Pe collapses for the fault
# window, then recovers. Watch the rotor angle swing and (here) settle.
dt = 0.001
t = np.arange(0, 3.0, dt)
delta = delta0
omega = 0.0                        # speed deviation (rad/s)
fault_on, fault_off = 0.1, 0.25    # fault clears after 150 ms
DELTA = np.zeros_like(t)
for k in range(len(t)):
    Pe = 0.0 if (fault_on <= t[k] < fault_off) else Pmax*np.sin(delta)
    domega = (ws/(2*H))*(Pm - Pe - D*omega)
    omega += domega*dt
    delta += omega*dt
    DELTA[k] = delta

# Critical clearing angle from the equal-area criterion (fault Pe = 0).
dmax = np.pi - delta0
dcr = np.arccos((Pm/Pmax)*(dmax - delta0) + np.cos(dmax))
print(f"steady angle delta0 = {np.degrees(delta0):.1f} deg")
print(f"critical clearing angle = {np.degrees(dcr):.1f} deg")
print(f"max swing reached = {np.degrees(DELTA.max()):.1f} deg")

# --- Governor droop: two units sharing a load increase ---
R1, R2 = 0.05, 0.04                # 5% and 4% droop
dload = 0.3                        # 0.3 pu extra load (pu)
df = -dload/(1/R1 + 1/R2)          # common frequency deviation
dP1, dP2 = -df/R1, -df/R2          # each unit's pickup
print(f"\nfrequency deviation = {df*100:.3f} %  ->  unit1 +{dP1:.3f} pu, unit2 +{dP2:.3f} pu")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))

ax1.plot(t, np.degrees(DELTA), color="#2563eb")
ax1.axhline(np.degrees(dcr), ls="--", color="#dc2626", label="critical clearing angle")
ax1.set_xlabel("time (s)"); ax1.set_ylabel("rotor angle (deg)")
ax1.set_title("Swing equation: rotor angle after a fault")
ax1.legend(); ax1.grid(True)

d = np.linspace(0, np.pi, 300)
ax2.plot(np.degrees(d), Pmax*np.sin(d), color="#16a34a", label="Pe = Pmax sin(delta)")
ax2.axhline(Pm, color="#dc2626", label="Pm (input)")
ax2.fill_between(np.degrees(d), Pm, Pmax*np.sin(d),
                 where=(d > delta0) & (d < dcr), alpha=0.3, color="#16a34a")
ax2.set_xlabel("rotor angle (deg)"); ax2.set_ylabel("power (pu)")
ax2.set_title("Equal-area criterion"); ax2.legend(); ax2.grid(True)

plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Push fault_off to 0.4 s: the rotor swings past recovery (unstable).
#   2. Add damping D = 2: oscillations decay faster.
