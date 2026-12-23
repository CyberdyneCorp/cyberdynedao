# Two simulations in one lab:
#  (A) coulomb-counting SoC vs a biased sensor (shows drift),
#  (B) passive balancing of four series cells drifting apart.
# Pure numpy + matplotlib, module level only.
import numpy as np
import matplotlib.pyplot as plt

# ---- (A) Coulomb counting with a current-sensor bias ----
Q_Ah = 3.0
Q_coulomb = Q_Ah * 3600.0
dt = 1.0                          # 1 s steps
T = int(2*3600)                   # 2 hours
soc_true = 0.90
soc_est = 0.90
bias = 0.05                       # 50 mA sensor bias (estimator only)
I_load = 1.5                      # constant 1.5 A discharge

t_hist = np.zeros(T)
true_hist = np.zeros(T)
est_hist = np.zeros(T)
for k in range(T):
    soc_true = soc_true - (I_load*dt)/Q_coulomb
    soc_est = soc_est - ((I_load + bias)*dt)/Q_coulomb   # biased measurement
    t_hist[k] = k/3600.0
    true_hist[k] = soc_true*100
    est_hist[k] = soc_est*100

err = est_hist[-1] - true_hist[-1]
print(f"(A) after 2 h: true SoC={true_hist[-1]:.1f}%, est SoC={est_hist[-1]:.1f}%, drift={err:.2f}%")

# ---- (B) Passive balancing of 4 series cells ----
vcells = np.array([3.95, 4.05, 4.00, 4.12])   # initial spread (V)
steps = 600                       # minutes
bleed_k = 0.02                    # bleed strength
V = np.zeros((steps, 4))
for k in range(steps):
    vavg = vcells.mean()
    # bleed only cells above the average (passive: never adds charge)
    over = np.maximum(vcells - vavg, 0.0)
    vcells = vcells - bleed_k*over
    V[k] = vcells
print(f"(B) start spread={4.12-3.95:.3f} V, final spread={V[-1].max()-V[-1].min():.4f} V")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(t_hist, true_hist, color="#16a34a", label="true SoC")
ax1.plot(t_hist, est_hist, color="#dc2626", ls="--", label="coulomb-counted (biased)")
ax1.set_xlabel("time (h)"); ax1.set_ylabel("SoC (%)")
ax1.set_title("(A) Coulomb-counting drift"); ax1.legend(); ax1.grid(True)

for j, color in enumerate(["#2563eb", "#dc2626", "#16a34a", "#f59e0b"]):
    ax2.plot(np.arange(steps), V[:, j], color=color, label=f"cell {j+1}")
ax2.set_xlabel("time (min)"); ax2.set_ylabel("cell voltage (V)")
ax2.set_title("(B) Passive balancing converges"); ax2.legend(); ax2.grid(True)
plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Set bias = 0.0 in (A): the estimate tracks truth exactly (no drift).
#   2. Raise bleed_k in (B): cells converge faster (but waste more energy as heat).
