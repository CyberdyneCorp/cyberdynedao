
# Case study: a 6-DoF pick-and-place cell

Tie it together with an industrial **pick-and-place** cell: a 6R arm with a
spherical wrist, a 2D/3D camera, and a conveyor. The full pipeline chains every
idea from the track.

```mermaid
flowchart LR
    CAM[Camera: detect & pose] --> IK[Inverse kinematics]
    IK --> PLAN[Trajectory optimization]
    PLAN --> CTL[Computed-torque tracking]
    CTL --> GRASP[Impedance grasp + force check]
    GRASP --> PLACE[Place & retreat] --> CAM
```

Design decisions and the numbers behind them:

- **Vision -> pose**: hand-eye calibration gives the object pose in the base
  frame; closed-form IK (spherical wrist) returns up to 8 solutions, pruned by
  joint limits and continuity from the current pose.
- **Path**: a min-jerk / collision-aware trajectory keeps cycle time low while
  respecting torque limits — cycle time often dominated by accel/decel, not
  cruise.
- **Tracking**: computed-torque with gravity compensation holds sub-millimetre
  path error at high speed.
- **Grasp**: switch to impedance/force control on approach so a misaligned part
  is guided in rather than jammed.

Reducing the trajectory's peak acceleration lengthens the move only modestly while
sharply cutting peak motor torque — the classic throughput-vs-torque trade the
cell designer tunes:

```plot
{"title": "Cycle time and peak torque vs accel limit (normalized)", "xLabel": "acceleration limit (norm)", "yLabel": "value (norm)", "xRange": [0.5,3], "yRange": [0,3.5], "grid": true, "functions": [{"expr": "1/x + 0.5", "label": "cycle time", "color": "#2563eb"}, {"expr": "x", "label": "peak torque", "color": "#dc2626"}]}
```

```python
import numpy as np

# Pick the best of multiple IK solutions: closest to current joints, in limits
def select_solution(solutions, q_now, q_min, q_max):
    feasible = [q for q in solutions if np.all(q >= q_min) and np.all(q <= q_max)]
    if not feasible:
        return None
    return min(feasible, key=lambda q: np.linalg.norm(np.asarray(q) - q_now))
```

The lesson: a working cell is a *system* — perception, kinematics, planning and
control co-designed — and reliability comes from how the stages hand off, not from
any single clever algorithm.

**Next:** check your understanding with a short quiz.
