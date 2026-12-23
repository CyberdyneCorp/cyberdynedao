
# Workspace and degrees of freedom

The **workspace** is the set of poses the end-effector can reach. We distinguish
the **reachable workspace** (positions the tool can touch in *some* orientation)
from the smaller **dexterous workspace** (positions reachable in *every*
orientation). Reach, joint limits and self-collision all shrink it.

For a planar 2-link arm with lengths $\ell_1,\ell_2$, the reachable set is an
annulus: the tool distance from the base ranges between $|\ell_1-\ell_2|$ and
$\ell_1+\ell_2$. Inside that ring most points are reachable in **two** ways —
"elbow up" and "elbow down".

```plot
{"title": "Planar 2-link reach: tool x vs elbow angle (l1=l2=1)", "xLabel": "shoulder angle (rad)", "yLabel": "tool x position", "xRange": [0,3.14], "yRange": [-2,2], "grid": true, "functions": [{"expr": "cos(x) + cos(2*x)", "label": "x = l1*cos(t) + l2*cos(2t)", "color": "#2563eb"}]}
```

**Degrees of freedom** count the independent ways the tool can move. Six DoF span
all of position and orientation in space; fewer means a *constrained* task space
(a 4-DoF SCARA cannot tilt its tool). Extra joints beyond six make a robot
**redundant** — many configurations reach the same pose, which is useful for
dodging obstacles and singularities.

```mermaid
flowchart LR
    DOF[Required task DoF] --> CHK{Robot DoF vs task}
    CHK -->|robot < task| UND[Under-actuated: cannot reach all poses]
    CHK -->|robot = task| EXA[Exactly determined]
    CHK -->|robot > task| RED[Redundant: extra freedom]
```

**Next:** describing pose with homogeneous transformations.
