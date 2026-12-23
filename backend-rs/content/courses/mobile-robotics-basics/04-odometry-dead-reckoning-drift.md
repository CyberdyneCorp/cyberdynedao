# Odometry, dead-reckoning & drift

**Odometry** is estimating where the robot is by **integrating its own motion** —
counting wheel rotations (and/or IMU readings) and summing them up. It's the most
basic form of **dead-reckoning**: "I started here, I went this far at this heading,
so I must be there." It needs no external infrastructure, runs at high rate, and is
the backbone of every robot's short-term pose estimate.

From the encoders you measure how far each wheel turned in the last step (Δs per
wheel), form the body displacement and rotation, and update the pose:

$$ \Delta s = \frac{\Delta s_R + \Delta s_L}{2}, \quad \Delta\theta = \frac{\Delta s_R - \Delta s_L}{L} $$
$$ x \mathrel{+}= \Delta s\cos\theta, \quad y \mathrel{+}= \Delta s\sin\theta, \quad \theta \mathrel{+}= \Delta\theta $$

This is exactly the integration from the last labs, fed by **measured** wheel motion
instead of commanded speeds.

**Why it drifts.** Odometry **accumulates error**. Every step's estimate is built on
the previous one, so small errors never wash out — they **compound and grow without
bound**. The error sources:

- **Systematic errors** — wrong wheel radius, unequal wheels, wrong track width L.
  These bias *every* step the same way, so the path slowly bends. They can be
  **calibrated out** (e.g. the UMBmark figure-eight test).
- **Non-systematic errors** — **wheel slip** (the killer), bumps, uneven floors,
  picking the robot up. Random and unpredictable; calibration can't fix them.

```
   truth  ●────────────────────────────●  (where the robot really is)
                          ╱
 odometry  ●─────────────╱   (estimate drifts away — error grows with distance)
                        ↑ heading error rotates ALL future motion
```

**Heading error is the worst.** A small error in θ rotates **every subsequent
displacement**, so a tiny angular bias becomes a large position error far down the
path — position error from a heading bias grows roughly **linearly with distance
travelled**. This is why a robot that "knows" it drove in a straight line can end up
metres off after a long run.

**The fundamental limitation:** dead-reckoning is an **open-loop** estimate with no
reference to the outside world, so its uncertainty only ever **grows**. It's
excellent over **short** distances and **high rate**, terrible over **long** runs.
The cure is to **fuse** it with sensors that observe the environment (LiDAR, camera,
GPS) to *correct* the drift — which is exactly **localization** (next course). The
mental model for the whole field: **odometry predicts, sensing corrects**. Knowing
*why and how fast* odometry drifts tells you how often you must correct it.

The same dead-reckoning update in **MATLAB** (for the MATLAB REPL):

```matlab
L = 0.20; dsR = 0.011; dsL = 0.010;   % per-step wheel arc lengths (m)
pose = [0; 0; 0];                       % x, y, theta
for k = 1:50
    ds = (dsR + dsL)/2;
    dth = (dsR - dsL)/L;
    pose(1) = pose(1) + ds*cos(pose(3));
    pose(2) = pose(2) + ds*sin(pose(3));
    pose(3) = pose(3) + dth;
end
disp('final pose (x y theta):'); disp(pose')
```

You'll see drift bend a path next, when we add real sensors to fight it.
