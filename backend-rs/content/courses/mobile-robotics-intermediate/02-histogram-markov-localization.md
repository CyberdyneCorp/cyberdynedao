# Histogram & Markov localization

**Histogram localization** (a.k.a. **Markov localization** in its grid form) is the
Bayes filter made **concrete and discrete**: chop the space of poses into a grid of
cells, store a probability for each cell, and run predict/correct directly on that
array. It's the clearest way to *see* a belief move and sharpen, and it's the
foundation for understanding everything fancier.

**Representation.** The belief is just a list (or grid) of numbers — $p_i$ = the
probability the robot is in cell $i$ — that always **sum to 1**. For a robot on a
1-D corridor with N cells, that's an N-element array.

**The two steps on a grid:**

- **Prediction (move).** Shift the belief by the motion, blurred by motion noise.
  In 1-D, moving "one cell to the right" with some slip becomes a **convolution**:
  $\overline{p}_i = \sum_k p_{i-k}\, q_k$ where $q_k$ is the probability the motion
  actually moved k cells. This **spreads** the belief.
- **Correction (sense).** Multiply each cell's probability by the **measurement
  likelihood** there, then renormalize: $p_i = \eta\, L_i\, \overline{p}_i$. If the
  robot senses "a door" and only some cells are near doors, those cells get boosted.
  This **sharpens** the belief.

```
 corridor cells:   0   1   2   3   4   5   6   7
 belief (flat):   .12 .12 .12 .12 .12 .12 .12 .12   <- lost
   sense 'door' at cells 2 and 5 (likelier there):
 after correct:   .03 .03 .35 .06 .06 .35 .06 .06   <- two hypotheses!
   move right, sense again, repeat -> converges to one peak
```

**The headline strength: it handles multi-modality and global localization
natively.** Because every cell holds its own probability, the belief can have
**several peaks at once** — exactly what you need when the robot is lost and several
places look alike (two identical doors). Over a few sense/move cycles the ambiguity
resolves and the belief **collapses to a single peak**. A Gaussian/Kalman filter
*cannot* do this (it's stuck with one peak); the histogram filter can.

**The cost: it scales badly.** A grid over $(x, y, \theta)$ explodes:
**fine resolution × 3 dimensions = millions of cells** to update every step. The
**curse of dimensionality** makes pure grid localization impractical beyond small or
low-dimensional problems. That motivates the two efficient successors:

- **Kalman/EKF** — represent the (single) peak as a **Gaussian** → tiny, fast, but
  unimodal. *Next.*
- **Particle filter** — put probability only **where it matters** via samples →
  multi-modal *and* scalable. *Later.*

The shape of the corrected belief depends on **sensor confidence**. Drag the
confidence k below: a confident sensor (high k) produces a **sharp** belief peak
(low uncertainty), a vague sensor a **broad** one — the same effect the correction
step has on a real grid:

```plot
{"title": "Belief over cells after a measurement — drag the sensor confidence k", "xLabel": "cell position", "yLabel": "belief (normalised)", "xRange": [0, 10], "yRange": [0, 1.05], "controls": [{"name": "k", "label": "sensor confidence k", "range": [1, 8], "step": 1, "value": 3}], "functions": [{"expr": "exp(-0.5 * pow(k * (x - 5) / 3, 2))", "label": "belief peak at cell 5", "color": "#2563eb"}]}
```

The histogram filter is the **conceptual** workhorse: it shows the Bayes filter
working on a real array of numbers, demonstrates global localization and
multi-modal belief, and exposes exactly why we need smarter representations.

The discrete sense/move update in **MATLAB** (for the MATLAB REPL):

```matlab
world = [0 1 0 0 1 0 1 0 0 0];   % 1 = door
belief = ones(1, 10) / 10;        % flat: lost
z = 1;                            % sensed a door
like = world*0.9 + (1 - world)*0.1;   % P(hit)=0.9 where door matches
if z == 0, like = 1 - like; end
belief = like .* belief;
belief = belief / sum(belief);    % CORRECT: normalise
belief = 0.8*circshift(belief, 1) + 0.2*belief;   % PREDICT: move +1, slip
disp('belief after one sense/move:'); disp(belief)
```

You'll build the full filter next — and watch a flat belief converge to a confident
peak.
