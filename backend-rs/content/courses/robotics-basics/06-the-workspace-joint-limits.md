# The workspace & joint limits

The **workspace** is every point the end-effector can reach. For the 2-link arm (no joint limits) it's an **annulus**: an outer radius $l_1+l_2$ (arm stretched straight) and an inner radius $|l_1-l_2|$ (folded back). Press **Play** to sweep both joints and trace it:

```plot
{"title": "The arm sweeps its workspace (press Play)", "equal": true, "grid": true, "xRange": [-2.6, 2.6], "yRange": [-2.6, 2.6], "parametric": [{"x": "u*(1.2*cos(2*t))", "y": "u*(1.2*sin(2*t))", "param": "u", "range": [0, 1], "color": "#334155", "label": "link 1"}, {"x": "(1.2*cos(2*t))+u*(1.0*cos((2*t)+(3*t)))", "y": "(1.2*sin(2*t))+u*(1.0*sin((2*t)+(3*t)))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link 2"}, {"x": "2.2*cos(s)", "y": "2.2*sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "outer reach r = l₁+l₂"}, {"x": "0.2*cos(s)", "y": "0.2*sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "inner limit |l₁−l₂|"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "base"}, {"xExpr": "1.2*cos(2*t)", "yExpr": "1.2*sin(2*t)", "color": "#f59e0b", "size": 7, "label": "joint 2"}, {"xExpr": "(1.2*cos(2*t))+(1.0*cos((2*t)+(3*t)))", "yExpr": "(1.2*sin(2*t))+(1.0*sin((2*t)+(3*t)))", "color": "#dc2626", "size": 8, "label": "end-effector", "trail": true}], "animate": {"param": "t", "range": [0, 6.283], "label": "sweep"}}
```

Real joints have **limits** (they can't spin forever), which carve the workspace down further, and the arm must avoid **self-collision** and obstacles. Designing a robot cell is largely about making sure every task point lies comfortably inside this reachable region — away from the boundary, where the arm loses dexterity (the singularities of a later lesson).

**Next:** test what you've learned.