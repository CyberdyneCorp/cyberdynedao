# Forward kinematics: where is the hand?

**Forward kinematics (FK)** answers: given the joint angles, where is the end-effector? You chain the per-link transforms and read off the tip. For a planar **2-link arm** with lengths $l_1, l_2$ it's pure trigonometry:

$$x = l_1\cos\theta_1 + l_2\cos(\theta_1+\theta_2), \qquad y = l_1\sin\theta_1 + l_2\sin(\theta_1+\theta_2).$$

**Drive the joints** and watch the hand move — FK is always a unique, well-defined answer:

```plot
{"title": "Drive a 2-link arm — forward kinematics", "equal": true, "grid": true, "xRange": [-0.6, 2.5], "yRange": [-1.6, 2.0], "parametric": [{"x": "u*(1.2*cos(rad(j1)))", "y": "u*(1.2*sin(rad(j1)))", "param": "u", "range": [0, 1], "color": "#334155", "label": "link 1"}, {"x": "(1.2*cos(rad(j1)))+u*(1.0*cos((rad(j1))+(rad(j2))))", "y": "(1.2*sin(rad(j1)))+u*(1.0*sin((rad(j1))+(rad(j2))))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link 2"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "base"}, {"xExpr": "1.2*cos(rad(j1))", "yExpr": "1.2*sin(rad(j1))", "color": "#f59e0b", "size": 7, "label": "joint 2"}, {"xExpr": "(1.2*cos(rad(j1)))+(1.0*cos((rad(j1))+(rad(j2))))", "yExpr": "(1.2*sin(rad(j1)))+(1.0*sin((rad(j1))+(rad(j2))))", "color": "#dc2626", "size": 8, "label": "end-effector"}], "controls": [{"name": "j1", "range": [-180, 180], "value": 35, "label": "joint 1  θ₁ (°)"}, {"name": "j2", "range": [-180, 180], "value": 45, "label": "joint 2  θ₂ (°)"}]}
```

For a general arm we compose transforms instead of writing trig by hand:

**MATLAB**
```matlab
l1 = 1.2; l2 = 1.0;
x = l1*cos(t1) + l2*cos(t1 + t2);
y = l1*sin(t1) + l2*sin(t1 + t2);
```

**Python (NumPy)**
```python
import numpy as np
l1, l2 = 1.2, 1.0
elbow = np.array([l1*np.cos(t1), l1*np.sin(t1)])
end   = elbow + np.array([l2*np.cos(t1+t2), l2*np.sin(t1+t2)])
```

The code lab runs this for several configurations.

**Next:** the set of all reachable points — the workspace.