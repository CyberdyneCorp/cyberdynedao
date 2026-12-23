# Robots, joints & degrees of freedom

A robot manipulator is a chain of rigid **links** connected by **joints**. Two joint types do almost everything:

- **Revolute** (R) — rotates, one angle $\theta$ (an elbow, a shoulder).
- **Prismatic** (P) — slides, one length $d$ (a linear actuator).

Each joint adds one **degree of freedom (DOF)**. The list of all joint values is the **configuration** $\mathbf q = (\theta_1, \theta_2, \dots)$ — a point in *configuration space*. A 6-DOF industrial arm needs 6 numbers to fully fix its pose (3 to position the hand, 3 to orient it).

Here is a single revolute joint — press **Play** to sweep the link through its rotation:

```plot
{"title": "A revolute joint: one link sweeping", "equal": true, "grid": true, "xRange": [-1.8, 1.8], "yRange": [-1.8, 1.8], "animate": {"param": "t", "range": [0, 6.283], "label": "joint angle θ"}, "parametric": [{"x": "u*1.5*cos(t)", "y": "u*1.5*sin(t)", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "joint"}, {"xExpr": "1.5*cos(t)", "yExpr": "1.5*sin(t)", "color": "#dc2626", "size": 8, "label": "tip", "trail": true}]}
```

Chain a few of these and you get an arm whose hand can be commanded anywhere in its reach — the subject of this course.

**Next:** the math of rotation and rigid transforms.