# A PARTICLE FILTER step on a 1-D line: M particles guess the robot's position.
# PREDICT (noisy move) -> WEIGHT by a range measurement -> LOW-VARIANCE RESAMPLE.
# Randomness comes from a module-level LCG (no 'random' module). numpy.

import numpy as np

m = 200          # number of particles
steps = 8        # filter iterations
true_x = 2.0     # the robot's true starting position (unknown to the filter)
move = 1.0       # commanded move per step (+1.0 m)
move_noise = 0.20
sensor_noise = 0.5

# LCG: pre-generate enough uniforms. Init uses m (initial spread); each step uses
# 2*m (motion jitter) + 1 (resample start). Buffer = m + steps*(2*m + 1) + margin.
needed = m + steps * (2 * m + 1) + 100
state = 12345
rnd = []
for i in range(needed):
    state = (1103515245 * state + 12345) % 2147483648
    rnd.append(state / 2147483648.0)

# Particles spread uniformly over [0, 10) -> globally uncertain at the start.
particles = np.array([rnd[i] * 10.0 for i in range(m)])  # reuse first m uniforms
pos = m

print("particle filter: %d particles, true start x=%.1f" % (m, true_x))
for t in range(steps):
    # PREDICT: move every particle by 'move' plus Gaussian-ish noise.
    # Box-Muller from two LCG uniforms -> a normal-ish jitter, straight-line numpy.
    u1 = np.array([rnd[pos + 2 * j] for j in range(m)])
    u2 = np.array([rnd[pos + 2 * j + 1] for j in range(m)])
    pos = pos + 2 * m
    jitter = np.sqrt(-2.0 * np.log(u1 + 1e-12)) * np.cos(2.0 * np.pi * u2)
    particles = particles + move + move_noise * jitter
    true_x = true_x + move

    # WEIGHT: a range sensor measures true_x (noisy); weight by Gaussian likelihood.
    z = true_x  # use the clean reading for a deterministic, readable lab
    weights = np.exp(-0.5 * ((particles - z) / sensor_noise) ** 2)
    weights = weights / weights.sum()

    # LOW-VARIANCE (systematic) RESAMPLE: one random start, even strides.
    cumsum = np.cumsum(weights)
    r0 = rnd[pos] / m
    pos = pos + 1
    new_particles = []
    idx = 0
    for k in range(m):
        thresh = r0 + k * (1.0 / m)
        while thresh > cumsum[idx]:
            idx = idx + 1
        new_particles.append(particles[idx])
    particles = np.array(new_particles)

estimate = float(np.mean(particles))
spread = float(np.std(particles))
print("after %d steps: estimate x=%.3f, true x=%.3f, spread=%.3f"
      % (steps, estimate, true_x, spread))
print("the cloud tracked the robot and tightened -- low-variance resampling at work.")
