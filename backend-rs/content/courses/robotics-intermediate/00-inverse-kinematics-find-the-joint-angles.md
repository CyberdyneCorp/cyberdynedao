# Inverse kinematics: find the joint angles

**Inverse kinematics (IK)** is the hard, useful direction: given a desired hand position $(x, y)$, what joint angles get there? For the 2-link arm there's a clean closed form (law of cosines):

$$\cos\theta_2 = \frac{x^2 + y^2 - l_1^2 - l_2^2}{2\,l_1 l_2}, \qquad \theta_1 = \operatorname{atan2}(y, x) - \operatorname{atan2}\big(l_2\sin\theta_2,\; l_1 + l_2\cos\theta_2\big).$$

Watch IK in action — the arm continuously solves for the joint angles that keep its hand on a **moving target** (the green dot); the red end-effector stays locked onto it:

```plot
{"title": "Inverse kinematics — the arm tracks a moving target", "equal": true, "grid": true, "xRange": [-0.4, 2.4], "yRange": [-0.6, 2.0], "parametric": [{"x": "u*(1.2*cos((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))", "y": "u*(1.2*sin((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))", "param": "u", "range": [0, 1], "color": "#334155", "label": "link 1"}, {"x": "(1.2*cos((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))+u*(1.0*cos(((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))+(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))", "y": "(1.2*sin((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))+u*(1.0*sin(((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))+(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link 2"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "base"}, {"xExpr": "1.2*cos((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))", "yExpr": "1.2*sin((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))", "color": "#f59e0b", "size": 7, "label": "joint 2"}, {"xExpr": "(1.2*cos((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))+(1.0*cos(((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))+(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))", "yExpr": "(1.2*sin((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))))+(1.0*sin(((atan2((0.7+0.5*sin(t)),(1.3+0.4*cos(t)))-atan2(1.0*sin(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))),1.2+1.0*cos(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0)))))))+(acos(((((1.3+0.4*cos(t)))^2+((0.7+0.5*sin(t)))^2-1.44-1.0)/(2*1.2*1.0))))))", "color": "#dc2626", "size": 8, "label": "end-effector", "trail": true}, {"xExpr": "(1.3+0.4*cos(t))", "yExpr": "(0.7+0.5*sin(t))", "color": "#16a34a", "size": 6, "label": "target"}], "animate": {"param": "t", "range": [0, 6.283], "label": "target position"}}
```

**MATLAB**
```matlab
c2 = (x^2 + y^2 - l1^2 - l2^2) / (2*l1*l2);
t2 = acos(c2);                                   % elbow-down
t1 = atan2(y, x) - atan2(l2*sin(t2), l1 + l2*cos(t2));
```

**Python (NumPy)**
```python
c2 = (x**2 + y**2 - l1**2 - l2**2) / (2*l1*l2)
t2 = np.arccos(c2)                               # elbow-down
t1 = np.arctan2(y, x) - np.arctan2(l2*np.sin(t2), l1 + l2*np.cos(t2))
```

**Next:** why IK can have several answers — or none.