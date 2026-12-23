# SLAM: mapping while localizing

So far the robot localized **against a known map**. But what if there is **no map**?
**SLAM — Simultaneous Localization And Mapping** — is the robot building a map *and*
localizing within it **at the same time**, from scratch. It's the cornerstone of
autonomous robots, AR headsets, and self-driving cars exploring new places.

**The chicken-and-egg problem:** to build a map you need to know where you are; to
know where you are you need a map. SLAM solves both **jointly** — and the magic is
that the **errors are correlated**: a landmark's position error and the robot's pose
error are coupled, so observing landmarks **constrains** the pose and vice-versa.
The estimate of the map and the path co-improve.

**Two dominant formulations:**

- **EKF-SLAM (filtering).** Extend the EKF (last course): the **state vector holds
  the robot pose *and* every landmark's position**, with one big joint covariance.
  Each observation updates the whole state, capturing the robot↔landmark
  correlations. Elegant, but the covariance is **N×N for N landmarks** → **O(N²)**
  per update, so it doesn't scale to large maps, and linearization errors
  accumulate.
- **Graph-based / pose-graph SLAM (smoothing).** Build a **graph**: **nodes** are
  robot poses (and/or landmarks), **edges** are constraints from odometry and
  measurements ("pose B is ≈ this transform from pose A"). Then **optimize** all
  poses at once to best satisfy the constraints (a sparse nonlinear least-squares
  problem: g2o, GTSAM, Ceres). This is the **modern standard** — sparse, scalable,
  and accurate.

```
  pose-graph SLAM:
   (x0)──odom──(x1)──odom──(x2)──odom──(x3)
     ╲                                  ╱
      ╲────────── loop closure ────────╱   "I've been here before!"
   nodes = poses, edges = constraints; optimize to minimize total error
```

**Loop closure — the make-or-break step.** As the robot drives, pose errors **drift**
(odometry again). When it **recognizes a previously visited place** (via scan/visual
matching — "place recognition"), it adds a **loop-closure constraint** linking the
current pose to the old one. Optimizing the graph then **redistributes the
accumulated error** around the whole loop, snapping the map into consistency — a
dramatic correction. Loop closure is what turns a drifting trajectory into a
**globally consistent** map. (False loop closures are catastrophic, so robust
matching matters.)

**The front-end / back-end split** organizes real systems:

- **Front-end** — process sensor data: extract features, match scans/images, detect
  loop closures, form constraints (the perception-heavy part).
- **Back-end** — optimize the graph / run the filter to produce the best poses + map
  (the estimation-heavy part).

**Variants by sensor:** **visual SLAM** (cameras — ORB-SLAM), **LiDAR SLAM** (point
clouds — scan matching / ICP), **visual-inertial** (camera + IMU — robust, used in
AR/drones). Whatever the sensor, the structure is the same: **drift, recognize,
constrain, optimize**.

SLAM is the grand synthesis of the whole track — motion models, sensors,
probabilistic estimation, the EKF/graph — combined so a robot can enter an unknown
world and come out with a map and a consistent trajectory. With a map in hand, the
next questions are **planning** a path through it and **driving** that path.
