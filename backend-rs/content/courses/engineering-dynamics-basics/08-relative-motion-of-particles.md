
# Relative motion of particles

Velocity and acceleration depend on the observer. For two particles A and B viewed from a *non-rotating* translating frame, vectors simply add:
$$\mathbf r_B=\mathbf r_A+\mathbf r_{B/A},\qquad \mathbf v_B=\mathbf v_A+\mathbf v_{B/A},\qquad \mathbf a_B=\mathbf a_A+\mathbf a_{B/A}.$$
Here $\mathbf v_{B/A}$ is the velocity of B *as seen from A*. The classic application is a boat crossing a river: the boat's velocity relative to the ground is its velocity relative to the water plus the current. To go straight across, the heading must be angled upstream so the cross-stream component cancels the drift.

Example: a boat moves at $3\,$m/s relative to water; current is $1.5\,$m/s. To track straight across, $\sin\alpha=1.5/3=0.5$, so aim $30^\circ$ upstream; ground speed across is $3\cos 30^\circ\approx 2.6\,$m/s.

```plot
{"title": "Cross-stream ground speed vs heading", "xLabel": "heading from across (deg)", "yLabel": "v across (m/s)", "xRange": [0,60], "yRange": [0,3], "grid": true, "functions": [{"expr": "3*cos(x*0.01745)", "label": "3 cos(alpha)", "color": "#dc2626"}]}
```

**Next:** the bridge from kinematics to forces.
