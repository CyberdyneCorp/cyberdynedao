# A particle filter localizes a 1-D robot from noisy position measurements, with NO
# Gaussian assumption. Loop: predict (move + process noise), weight by a Gaussian
# likelihood, then LOW-VARIANCE resample. Randomness comes from a hand-rolled LCG
# (no random module). All numpy at MODULE level, straight-line. Deterministic.

import numpy as np

steps = 40
npart = 400

# Deterministic pseudo-random stream via a linear congruential generator (LCG),
# mapped to U(0,1). (The sandbox has no random module.)
count = npart + steps * (2 * npart + 1) + 10
state = 12345
lcg = np.zeros(count)
for i in range(count):
    state = (1103515245 * state + 12345) % 2147483648
    lcg[i] = state / 2147483648.0
cursor = 0

# Ground truth: robot drifts right at 1.0 unit/step. Deterministic measurement noise.
k = np.arange(steps)
truth = 1.0 * k
raw = np.sin(2.7 * k) + np.sin(6.3 * k + 1.0) + np.sin(13.9 * k + 2.0)
z_all = truth + 1.5 * (raw - raw.mean()) / raw.std()

move = 1.0          # known control (step size)
proc_std = 0.4      # process-noise std
meas_var = 2.25     # measurement-noise variance (sensor sigma^2 = 1.5^2)

# Initial particles spread uniformly over [-5, 5]; equal weights.
particles = -5.0 + 10.0 * lcg[cursor:cursor + npart]
cursor = cursor + npart
weights = np.ones(npart) / npart

est = np.zeros(steps)
for t in range(steps):
    # PREDICT: move every particle and add Gaussian-ish process noise.
    # Box-Muller turns two uniforms into a standard normal (module-level numpy).
    u1 = lcg[cursor:cursor + npart]
    u2 = lcg[cursor + npart:cursor + 2 * npart]
    cursor = cursor + 2 * npart
    gauss = np.sqrt(-2.0 * np.log(u1 + 1e-12)) * np.cos(2.0 * np.pi * u2)
    particles = particles + move + proc_std * gauss

    # UPDATE: weight by the Gaussian measurement likelihood, then normalise.
    diff = z_all[t] - particles
    weights = np.exp(-(diff * diff) / (2.0 * meas_var))
    weights = weights / weights.sum()
    est[t] = float(np.sum(weights * particles))

    # LOW-VARIANCE (systematic) resampling: one offset, evenly spaced pointers.
    positions = (np.arange(npart) + lcg[cursor]) / npart
    cursor = cursor + 1
    cumsum = np.cumsum(weights)
    idx = np.searchsorted(cumsum, positions)
    idx = np.clip(idx, 0, npart - 1)
    particles = particles[idx]
    weights = np.ones(npart) / npart

err = float(np.sqrt(np.mean((est - truth) ** 2)))
print("particle filter: %d particles, %d steps" % (npart, steps))
print("final estimate %.2f (truth %.1f)" % (est[-1], truth[-1]))
print("RMS tracking error = %.3f" % err)
print("the weighted swarm tracks the robot with no Gaussian/linearity assumption;")
print("low-variance resampling fights degeneracy while keeping particle diversity.")
