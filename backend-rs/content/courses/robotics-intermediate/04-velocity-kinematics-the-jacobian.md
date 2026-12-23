# Velocity kinematics & the Jacobian

The **Jacobian** $J(\mathbf q)$ is the matrix that maps **joint velocities** to **end-effector velocity**:

$$\dot{\vec x} = J(\mathbf q)\,\dot{\mathbf q}.$$

Each column is how the tip moves when one joint turns. For the 2-link arm,

$$J = \begin{bmatrix} -l_1 s_1 - l_2 s_{12} & -l_2 s_{12} \\ \;\;l_1 c_1 + l_2 c_{12} & \;\;l_2 c_{12} \end{bmatrix},$$

with $s_1=\sin\theta_1$, $s_{12}=\sin(\theta_1+\theta_2)$, etc. Drive the joints and watch the **tip-velocity arrow** produced by turning joint 1 alone (the first column of $J$):

```plot
{"title": "The Jacobian: how joint speed becomes tip velocity", "equal": true, "grid": true, "xRange": [-0.6, 2.5], "yRange": [-1.6, 2.0], "parametric": [{"x": "u*(1.2*cos(rad(j1)))", "y": "u*(1.2*sin(rad(j1)))", "param": "u", "range": [0, 1], "color": "#334155", "label": "link 1"}, {"x": "(1.2*cos(rad(j1)))+u*(1.0*cos((rad(j1))+(rad(j2))))", "y": "(1.2*sin(rad(j1)))+u*(1.0*sin((rad(j1))+(rad(j2))))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link 2"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "base"}, {"xExpr": "1.2*cos(rad(j1))", "yExpr": "1.2*sin(rad(j1))", "color": "#f59e0b", "size": 7, "label": "joint 2"}, {"xExpr": "(1.2*cos(rad(j1)))+(1.0*cos((rad(j1))+(rad(j2))))", "yExpr": "(1.2*sin(rad(j1)))+(1.0*sin((rad(j1))+(rad(j2))))", "color": "#dc2626", "size": 8, "label": "end-effector"}], "vectors": [{"fromExpr": ["(1.2*cos(rad(j1)))+1.0*cos((rad(j1))+(rad(j2)))", "(1.2*sin(rad(j1)))+1.0*sin((rad(j1))+(rad(j2)))"], "xExpr": "((1.2*cos(rad(j1)))+1.0*cos((rad(j1))+(rad(j2))))+0.5*(-1.2*sin(rad(j1))-1.0*sin((rad(j1))+(rad(j2))))", "yExpr": "((1.2*sin(rad(j1)))+1.0*sin((rad(j1))+(rad(j2))))+0.5*(1.2*cos(rad(j1))+1.0*cos((rad(j1))+(rad(j2))))", "color": "#9333ea", "label": "tip velocity (θ₁̇ = 1)"}], "controls": [{"name": "j1", "range": [-180, 180], "value": 35, "label": "joint 1  θ₁ (°)"}, {"name": "j2", "range": [-180, 180], "value": 45, "label": "joint 2  θ₂ (°)"}]}
```

The Jacobian is the workhorse of robot control: invert it to turn a desired Cartesian velocity into joint commands ($\dot{\mathbf q} = J^{-1}\dot{\vec x}$), and its **transpose** maps end-effector forces to joint torques ($\vec\tau = J^{T}\vec F$). It also drives **numerical IK** (the code lab).

**Next:** where the Jacobian breaks down — singularities & manipulability.