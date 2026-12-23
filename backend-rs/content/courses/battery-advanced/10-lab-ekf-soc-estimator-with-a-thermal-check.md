# A simplified extended Kalman filter (EKF) estimating SoC of an RC-model cell,
# plus a lumped thermal trace alongside. Pure numpy + matplotlib, module level.
import numpy as np
import matplotlib.pyplot as plt

# ---- cell + model parameters ----
Q_Ah = 3.0
Q_coulomb = Q_Ah*3600.0
R0, R1, C1 = 0.05, 0.03, 1000.0
dt = 1.0
N = 1200                              # 20 minutes

# OCV(SoC) on a grid (same family as the Basics lab)
sg = np.linspace(0, 1, 400)
og = 3.3 + 0.9*sg - 0.25*np.exp(-12*sg) + 0.15*np.exp(8*(sg - 1))

# a current profile: discharge pulses
I = np.zeros(N)
I[100:400] = 2.0
I[600:1000] = 4.0

# ---- "true" cell (what we measure noisily) ----
soc_true = 0.80
v1_true = 0.0
y_meas = np.zeros(N)
soc_true_hist = np.zeros(N)
rng = np.random.default_rng(0)
for k in range(N):
    ocv = np.interp(soc_true, sg, og)
    v1_true = v1_true*np.exp(-dt/(R1*C1)) + R1*(1 - np.exp(-dt/(R1*C1)))*I[k]
    y_meas[k] = ocv - R0*I[k] - v1_true + rng.normal(0, 0.005)   # 5 mV noise
    soc_true_hist[k] = soc_true
    soc_true = soc_true - (I[k]*dt)/Q_coulomb

# ---- EKF starting from a WRONG initial SoC ----
x = np.array([0.60, 0.0])             # [SoC, V1] bad guess (true is 0.80)
P = np.diag([0.05, 1e-4])
Qn = np.diag([1e-7, 1e-6])            # process noise
Rn = 0.005**2                         # measurement noise
a1 = np.exp(-dt/(R1*C1))
soc_est_hist = np.zeros(N)
T = 25.0; m_cp = 0.045*900; hA = 0.4; Tcool = 25.0
T_hist = np.zeros(N)
for k in range(N):
    # predict
    x[0] = x[0] - (I[k]*dt)/Q_coulomb
    x[1] = x[1]*a1 + R1*(1 - a1)*I[k]
    F = np.array([[1.0, 0.0], [0.0, a1]])
    P = F @ P @ F.T + Qn
    # measurement prediction + Jacobian (numeric OCV slope)
    ocv = np.interp(x[0], sg, og)
    slope = np.interp(x[0] + 1e-3, sg, og) - np.interp(x[0] - 1e-3, sg, og)
    dOCV = slope/2e-3
    y_pred = ocv - R0*I[k] - x[1]
    H = np.array([[dOCV, -1.0]])
    S = (H @ P @ H.T)[0, 0] + Rn
    K = (P @ H.T)/S
    x = x + (K.ravel())*(y_meas[k] - y_pred)
    P = (np.eye(2) - K @ H) @ P
    soc_est_hist[k] = x[0]
    # thermal trace driven by the same current
    T = T + dt*(I[k]**2*R0 - hA*(T - Tcool))/m_cp
    T_hist[k] = T

t = np.arange(N)*dt/60.0
err0 = (soc_est_hist[0] - soc_true_hist[0])*100
errN = (soc_est_hist[-1] - soc_true_hist[-1])*100
print(f"EKF SoC error: start {err0:.1f}%  ->  end {errN:.2f}%  (converged)")
print(f"peak cell temperature: {T_hist.max():.1f} C")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(t, soc_true_hist*100, color="#16a34a", lw=2, label="true SoC")
ax1.plot(t, soc_est_hist*100, color="#dc2626", ls="--", label="EKF estimate")
ax1.set_xlabel("time (min)"); ax1.set_ylabel("SoC (%)")
ax1.set_title("EKF converges from a wrong start"); ax1.legend(); ax1.grid(True)
ax2.plot(t, T_hist, color="#2563eb", lw=2)
ax2.set_xlabel("time (min)"); ax2.set_ylabel("temperature (C)")
ax2.set_title("Lumped thermal trace under the load"); ax2.grid(True)
plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Start x = [0.95, 0.0]: the EKF still converges down to the truth.
#   2. Raise Rn (trust the model more): convergence slows and rides through noise.
