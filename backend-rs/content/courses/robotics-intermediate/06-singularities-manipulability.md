# Singularities & manipulability

A **singularity** is a configuration where the Jacobian loses rank — $\det J = 0$. There the arm can't instantaneously move in some Cartesian direction, and $J^{-1}$ blows up (commanded joint speeds explode). For the 2-link arm this happens when $\theta_2 = 0$ or $\pi$ (arm straight or fully folded).

The **manipulability ellipse** visualises this: feed a unit circle of joint rates through $J$ and you get the set of possible tip velocities. A fat, round ellipse means the arm is **dexterous** (moves easily every way); a flat, collapsed ellipse means it's **near a singularity**. Drive the joints — fold the elbow toward $0°$ and watch the ellipse flatten:

```plot
{"title": "Manipulability ellipse — fat = dexterous, flat = near a singularity", "equal": true, "grid": true, "xRange": [-0.6, 2.5], "yRange": [-1.6, 2.0], "parametric": [{"x": "u*(1.2*cos(rad(j1)))", "y": "u*(1.2*sin(rad(j1)))", "param": "u", "range": [0, 1], "color": "#334155", "label": "link 1"}, {"x": "(1.2*cos(rad(j1)))+u*(1.0*cos((rad(j1))+(rad(j2))))", "y": "(1.2*sin(rad(j1)))+u*(1.0*sin((rad(j1))+(rad(j2))))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link 2"}, {"x": "((1.2*cos(rad(j1)))+1.0*cos((rad(j1))+(rad(j2))))+0.45*((-1.2*sin(rad(j1))-1.0*sin((rad(j1))+(rad(j2))))*cos(s)+(-1.0*sin((rad(j1))+(rad(j2))))*sin(s))", "y": "((1.2*sin(rad(j1)))+1.0*sin((rad(j1))+(rad(j2))))+0.45*((1.2*cos(rad(j1))+1.0*cos((rad(j1))+(rad(j2))))*cos(s)+(1.0*cos((rad(j1))+(rad(j2))))*sin(s))", "param": "s", "range": [0, 6.283], "color": "#9333ea", "label": "velocity ellipse"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "base"}, {"xExpr": "1.2*cos(rad(j1))", "yExpr": "1.2*sin(rad(j1))", "color": "#f59e0b", "size": 7, "label": "joint 2"}, {"xExpr": "(1.2*cos(rad(j1)))+(1.0*cos((rad(j1))+(rad(j2))))", "yExpr": "(1.2*sin(rad(j1)))+(1.0*sin((rad(j1))+(rad(j2))))", "color": "#dc2626", "size": 8, "label": "end-effector"}], "controls": [{"name": "j1", "range": [-180, 180], "value": 35, "label": "joint 1  θ₁ (°)"}, {"name": "j2", "range": [-180, 180], "value": 45, "label": "joint 2  θ₂ (°)"}]}
```

Manipulability $w = \sqrt{\det(JJ^T)}$ is the ellipse's area; control schemes maximise it to keep the arm responsive and away from the speed blow-ups at singularities.

**Next:** test what you've learned.