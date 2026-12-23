# Simulate a Li-ion cell discharging at constant current.
# Model: SoC drops by coulomb counting; terminal voltage = OCV(SoC) - I*R0 - V1
# where V1 is a polarization RC branch. Pure numpy + matplotlib, module level.
import numpy as np
import matplotlib.pyplot as plt

# Cell parameters
Q_Ah = 3.0          # capacity (amp-hours)
R0 = 0.05           # series resistance (ohm)
R1 = 0.03           # polarization resistance (ohm)
C1 = 1000.0         # polarization capacitance (farad) -> tau = 30 s
Vcut = 3.0          # cut-off voltage

# OCV(SoC) as a smooth empirical curve (SoC in 0..1)
soc_grid = np.linspace(0, 1, 200)
ocv_grid = 3.3 + 0.9*soc_grid - 0.25*np.exp(-12*soc_grid) + 0.15*np.exp(8*(soc_grid - 1))

dt = 1.0                          # 1 second steps
Q_coulomb = Q_Ah * 3600.0         # capacity in coulombs

plt.figure(figsize=(8, 4))
for I, color in [(1.0, "#16a34a"), (3.0, "#2563eb"), (6.0, "#dc2626")]:
    soc = 1.0
    v1 = 0.0
    t_hist = []
    v_hist = []
    t = 0.0
    # discharge until cut-off or empty
    while soc > 0.0:
        ocv = np.interp(soc, soc_grid, ocv_grid)
        v1 = v1 + dt*(-v1/(R1*C1) + I/C1)     # RC branch update
        vterm = ocv - I*R0 - v1
        if vterm <= Vcut:
            break
        t_hist.append(t/60.0)                 # minutes
        v_hist.append(vterm)
        soc = soc - (I*dt)/Q_coulomb
        t = t + dt
    crate = I/Q_Ah
    plt.plot(t_hist, v_hist, color=color, lw=2, label=f"I={I:.0f} A ({crate:.1f}C)")
    print(f"I={I:.0f} A: ran {t/60.0:.1f} min, delivered {(1.0-soc)*Q_Ah:.2f} Ah")

plt.axhline(Vcut, ls="--", color="#94a3b8", label="cut-off")
plt.xlabel("time (min)"); plt.ylabel("terminal voltage (V)")
plt.title("Li-ion discharge curves at different C-rates")
plt.legend(); plt.grid(True); plt.show()

# Try it yourself:
#   1. Raise R0 to 0.15 (an aged cell): every curve sags and cuts off sooner.
#   2. Lower Vcut to 2.7: more capacity delivered, but deeper discharge ages it.
