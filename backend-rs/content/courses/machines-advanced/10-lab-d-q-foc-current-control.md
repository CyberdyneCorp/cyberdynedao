# Simulate the inner d-q current loop of field-oriented control on a PMSM.
# Two PI controllers regulate id and iq; we step the torque command (iq*) and
# watch the currents track. Module-level Euler simulation, numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

# PMSM electrical parameters
Rs = 0.5         # stator resistance (ohm)
Ld = 0.004       # d-axis inductance (H)
Lq = 0.004       # q-axis inductance (H)
psi = 0.1        # magnet flux linkage (Wb)
we = 300.0       # electrical speed (rad/s) -> couples d and q axes

# PI gains for both current loops (tuned for ~1 kHz bandwidth)
Kp = 8.0
Ki = 2000.0

dt = 2e-5        # 50 kHz control/sim step
t = np.arange(0, 0.02, dt)       # 20 ms

# References: id* = 0 (no field weakening), iq* steps from 0 to 30 A at t=2ms
id_ref = np.zeros_like(t)
iq_ref = np.where(t >= 0.002, 30.0, 0.0)

id_meas = np.zeros_like(t)
iq_meas = np.zeros_like(t)

id_i = 0.0; iq_i = 0.0           # PI integrators
id_s = 0.0; iq_s = 0.0           # state currents

for k in range(len(t)):
    # current errors
    ed = id_ref[k] - id_s
    eq = iq_ref[k] - iq_s
    # PI controllers (integrate the error)
    id_i += Ki*ed*dt
    iq_i += Ki*eq*dt
    vd_pi = Kp*ed + id_i
    vq_pi = Kp*eq + iq_i
    # decoupling feedforward: cancel the speed cross-coupling terms
    vd = vd_pi - we*Lq*iq_s
    vq = vq_pi + we*(Ld*id_s + psi)
    # PMSM electrical dynamics in the d-q frame (Euler step)
    did = (vd - Rs*id_s + we*Lq*iq_s)/Ld
    diq = (vq - Rs*iq_s - we*(Ld*id_s + psi))/Lq
    id_s += did*dt
    iq_s += diq*dt
    id_meas[k] = id_s
    iq_meas[k] = iq_s

torque = 1.5*(3/2.0)*psi*iq_meas  # T = (3/2)(P/2) psi iq, lumped constant

plt.figure(figsize=(8, 4.5))
plt.plot(t*1e3, iq_ref, "--", color="#94a3b8", label="iq* (command)")
plt.plot(t*1e3, iq_meas, color="#dc2626", lw=2, label="iq (measured)")
plt.plot(t*1e3, id_meas, color="#2563eb", lw=2, label="id (held at 0)")
plt.xlabel("time (ms)"); plt.ylabel("current (A)")
plt.title("FOC inner loop: iq tracks the torque step, id stays decoupled")
plt.legend(); plt.grid(True); plt.show()

settle = np.argmax(iq_meas > 0.95*30.0)
print(f"iq command   = 30 A")
print(f"iq reached 95% at t = {t[settle]*1e3:.2f} ms after the step")
print(f"id stayed near {np.max(np.abs(id_meas[t>0.005])):.2f} A (good decoupling)")

# Try it yourself:
#   1. Remove the decoupling terms (set them to 0): id gets disturbed by iq steps.
#   2. Raise Kp/Ki: faster tracking, but watch for overshoot/oscillation.
