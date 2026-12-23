# Simulate the central tension of scaling: lowering Vth speeds a gate up but
# raises off-state leakage exponentially. Plus a velocity-saturation drain current.
# Pure numpy + matplotlib, module level only.
import numpy as np
import matplotlib.pyplot as plt

kT_q = 0.02585          # thermal voltage (V)
Vdd = 1.0               # supply

# --- 1) Subthreshold I-V: exponential below Vth, set by the swing S ---
Vgs = np.linspace(0, 1.0, 400)
S_list = [70, 90, 110]                          # mV/decade
Vth = 0.35
Ion = 1e-3              # on-current reference (A)

# --- 2) Drain current with velocity saturation vs ideal square law ---
Vov = np.linspace(0, 0.7, 400)                  # gate overdrive Vgs - Vth
k = 2e-3
Esat = 0.5                                       # saturation "knee" overdrive
Id_ideal = 0.5*k*Vov**2
Id_velsat = 0.5*k*Vov**2 / (1 + Vov/Esat)        # velocity-saturated: more linear

fig, ax = plt.subplots(1, 2, figsize=(12, 4.5))

for S, color in zip(S_list, ("#16a34a", "#2563eb", "#dc2626")):
    # log10(Id) = log10(Ion) + (Vgs - Vth)/(S/1000) for Vgs < Vth, capped at Ion
    log_id = np.log10(Ion) + (Vgs - Vth)/(S/1000.0)
    Id = np.minimum(10**log_id, Ion)
    ax[0].semilogy(Vgs, Id, color=color, label=f"S = {S} mV/dec")
ax[0].axvline(Vth, ls="--", color="#94a3b8", label="Vth")
ax[0].set_xlabel("Vgs (V)"); ax[0].set_ylabel("Id (A, log)")
ax[0].set_title("Subthreshold leakage vs swing S")
ax[0].legend(); ax[0].grid(True, which="both")

# report the off-current (Vgs = 0) for each swing -- the leakage penalty
for S in S_list:
    Ioff = 10**(np.log10(Ion) + (0 - Vth)/(S/1000.0))
    print(f"S = {S} mV/dec -> Ioff at Vgs=0 is {Ioff:.2e} A ({Ion/Ioff:.0e}x below Ion)")

ax[1].plot(Vov, Id_ideal*1e3, color="#94a3b8", ls="--", label="ideal square law")
ax[1].plot(Vov, Id_velsat*1e3, color="#dc2626", label="velocity saturated")
ax[1].set_xlabel("gate overdrive Vgs - Vth (V)"); ax[1].set_ylabel("Id (mA)")
ax[1].set_title("Velocity saturation flattens Id")
ax[1].legend(); ax[1].grid(True)

plt.tight_layout(); plt.show()

# Gate-delay scaling estimate: tau ~ C*Vdd/Ion, with C falling as 1/kappa
kappa = np.array([1.0, 1.4, 2.0, 2.8])           # successive scaling factors
rel_delay = 1.0/kappa                            # delay improves ~ 1/kappa
print("relative gate delay across nodes:", np.round(rel_delay, 3))

# Try it yourself:
#   1. Raise Vth to 0.5: Ioff drops a lot, but on-current overdrive shrinks (slower).
#   2. Shrink Esat: velocity saturation bites earlier (shorter channel).
#   3. The MATLAB way: semilogy(), element-wise .^ and ./, min()/max().
