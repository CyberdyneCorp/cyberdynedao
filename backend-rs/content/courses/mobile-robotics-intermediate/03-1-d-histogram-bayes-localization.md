# HISTOGRAM (MARKOV) LOCALIZATION on a 1-D ring of cells. The world has 'doors'
# at known cells; the robot senses door/no-door (noisily) and moves right one cell
# each step. Start LOST (flat belief) -> watch it converge to a single peak. numpy.

import numpy as np

# A cyclic corridor of 10 cells; 1 = door, 0 = wall, at known locations.
world = np.array([0, 1, 0, 0, 1, 0, 1, 0, 0, 0], dtype=float)
n = 10

# Sensor model: P(measure correctly) = 0.9, P(error) = 0.1.
p_hit = 0.9
p_miss = 0.1

# Motion model: commanded +1 cell, but noisy: 0.8 lands right, 0.1 under, 0.1 over.
p_exact = 0.8
p_under = 0.1
p_over = 0.1

# Belief starts FLAT -> the robot is globally lost.
belief = np.ones(n) / n

# The true robot starts at cell 0; it SENSES then MOVES +1 each step. The readings
# below are taken at true cells 0,1,2,3,4 (doors at 1,4,6) -> [0, 1, 0, 0, 1].
measurements = [0, 1, 0, 0, 1]   # what the (noisy) sensor reports each step
true_cell = 0

print("histogram localization on %d cells, doors at %s" % (n, list(np.flatnonzero(world))))
print("start: flat belief, max prob = %.3f at cell %d" % (belief.max(), int(belief.argmax())))

for z in measurements:
    # CORRECT (sense): boost cells whose door-state matches the reading.
    like = np.where(world == z, p_hit, p_miss)
    belief = like * belief
    belief = belief / belief.sum()

    # PREDICT (move +1 cell, with slip): circular convolution of the 3-tap kernel.
    belief = (
        p_exact * np.roll(belief, 1)
        + p_under * np.roll(belief, 0)
        + p_over * np.roll(belief, 2)
    )
    true_cell = (true_cell + 1) % n

best = int(belief.argmax())
print("after %d sense/move cycles:" % len(measurements))
print("  belief peak = %.3f at cell %d (true cell %d)" % (belief.max(), best, true_cell))
print("  belief: %s" % np.round(belief, 3).tolist())
print("a flat (lost) belief converged toward the true cell -- Bayes filter at work.")
