# Run the quadrotor equations of motion yourself.
# We integrate the (decoupled hover) Newton-Euler model with simple Euler steps:
#   vertical:  m * w_dot = T - m*g       (w = climb rate, up positive)
#   pitch:     Ixx * q_dot = tau         (q = pitch rate)
# Identical EOM whether you derived it via Newton, Lagrange, or Hamilton.

m = 1.0       # mass (kg)
g = 9.81      # gravity (m/s^2)
Ixx = 0.01    # roll/pitch inertia (kg m^2)

T = m * g + 0.5   # thrust just above weight -> gentle climb
tau = 0.002       # small constant pitch moment (N m)
dt = 0.01         # timestep (s)

z = 0.0; w = 0.0          # altitude, vertical velocity
theta = 0.0; q = 0.0      # pitch angle (rad), pitch rate
for step in range(300):   # simulate 3 seconds
    w += ((T - m * g) / m) * dt   # Newton:  m*w_dot = T - m*g
    z += w * dt
    q += (tau / Ixx) * dt         # Euler:   Ixx*q_dot = tau
    theta += q * dt

print("after 3 s of flight:")
print("  altitude   =", round(z, 2), "m")
print("  climb rate =", round(w, 2), "m/s")
print("  pitch      =", round(theta * 57.2958, 1), "deg")

# Try it yourself:
#   1. Set T = m*g exactly -> it hovers (altitude stays ~0).
#   2. Set tau = 0 -> pitch stays level. Raise Ixx -> it pitches slower.
#   3. Lower dt to 0.001 for a more accurate integration.
