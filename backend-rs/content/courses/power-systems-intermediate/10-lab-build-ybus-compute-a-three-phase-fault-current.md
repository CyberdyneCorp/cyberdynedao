# Build the bus admittance matrix Ybus for a small network, then drive a simple
# Gauss-Seidel power-flow sweep and a symmetrical fault-current calculation.
import numpy as np
import matplotlib.pyplot as plt

# --- 3-bus network, all in per-unit on a 100 MVA base ---
# Line series impedances (R + jX) between buses.
z12 = 0.02 + 0.06j
z13 = 0.08 + 0.24j
z23 = 0.06 + 0.18j
y12, y13, y23 = 1/z12, 1/z13, 1/z23

# Ybus: diagonal = sum of incident admittances, off-diag = -branch admittance.
Ybus = np.array([
    [y12 + y13, -y12,      -y13],
    [-y12,       y12 + y23, -y23],
    [-y13,      -y23,        y13 + y23],
])
print("Ybus (per-unit):")
print(np.round(Ybus, 3))

# --- Symmetrical (3-phase) fault current at each bus ---
# Zbus = inverse of Ybus; the diagonal is the Thevenin impedance at that bus.
Zbus = np.linalg.inv(Ybus)
Vpre = 1.0                            # prefault voltage (pu)
Ifault = np.array([Vpre/abs(Zbus[i, i]) for i in range(3)])

# Convert bus 1's fault to real amps on a 138 kV system.
Sbase, Vbase = 100e6, 138e3
Ibase = Sbase/(np.sqrt(3)*Vbase)
print(f"\nThevenin |Z| at each bus: {np.round(np.abs(np.diag(Zbus)), 3)}")
print(f"fault current (pu) at each bus: {np.round(Ifault, 2)}")
print(f"bus 1 fault current: {Ifault[0]*Ibase/1000:.1f} kA")

# --- A tiny Gauss-Seidel voltage sweep (bus 1 = slack, buses 2,3 = PQ loads) ---
S = np.array([0.0, -0.5 - 0.2j, -0.6 - 0.25j])   # injected power (loads negative)
V = np.array([1.0 + 0j, 1.0 + 0j, 1.0 + 0j])
history = []
for _ in range(20):
    for i in (1, 2):
        inj = (np.conj(S[i]/V[i]) - sum(Ybus[i, k]*V[k] for k in range(3) if k != i))
        V[i] = inj/Ybus[i, i]
    history.append(abs(V[2]))

print(f"\nfinal bus voltages (pu mag): {np.round(np.abs(V), 4)}")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.bar([1, 2, 3], Ifault, color=["#dc2626", "#16a34a", "#2563eb"])
ax1.set_xlabel("bus"); ax1.set_ylabel("fault current (pu)")
ax1.set_title("Symmetrical fault current per bus"); ax1.grid(True, axis="y")

ax2.plot(range(1, len(history)+1), history, "o-", color="#2563eb")
ax2.set_xlabel("Gauss-Seidel iteration"); ax2.set_ylabel("|V3| (pu)")
ax2.set_title("Power-flow voltage converging"); ax2.grid(True)

plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Halve z12 (a stronger tie): bus fault currents rise.
#   2. Increase the load at bus 3: its converged voltage sags further.
