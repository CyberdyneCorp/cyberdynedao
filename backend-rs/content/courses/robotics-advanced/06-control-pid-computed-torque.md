# Control: PID & computed torque

A trajectory says where the joint *should* be; **control** drives the real joint there despite friction, payload and modelling error. The workhorse is **PID**:

$$\tau = K_p\,e + K_i\!\int e\,dt + K_d\,\dot e, \qquad e = q_{\text{des}} - q.$$

- $K_p$ (proportional) pulls toward the target,
- $K_d$ (derivative) damps oscillation,
- $K_i$ (integral) erases steady-state error.

Tuning is a balance: too little damping overshoots and rings; too much is sluggish. Slide the damping and watch a joint's step response settle:

```plot
{"title": "Joint step response — tune the damping", "xLabel": "time", "yLabel": "angle", "xRange": [0, 10], "yRange": [0, 1.8], "animate": {"param": "t", "range": [0, 10], "label": "time"}, "controls": [{"name": "z", "range": [0.05, 1.2], "value": 0.25, "label": "damping (∝ K_d)"}], "functions": [{"expr": "1 - exp(-z*x)*cos(3*x)", "label": "q(t) toward setpoint = 1", "color": "#2563eb"}, {"expr": "1", "label": "setpoint", "color": "#94a3b8"}], "points": [{"xExpr": "t", "yExpr": "1 - exp(-z*t)*cos(3*t)", "color": "#dc2626", "size": 6, "trail": true}]}
```

For high performance we go **model-based**: **computed-torque control** uses the dynamics $\mathbf M, \mathbf C, \mathbf g$ to cancel the nonlinearities and feed-forward the torque the trajectory needs, leaving PID only the small error to clean up. This is how modern arms move fast *and* accurately.

**Next:** put trajectories and the Jacobian together in code.