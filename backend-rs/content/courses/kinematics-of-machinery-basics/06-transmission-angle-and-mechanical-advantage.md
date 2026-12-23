
# Transmission angle and mechanical advantage

The **transmission angle** $\mu$ is the acute angle between the coupler and the
output link (rocker). It measures how effectively force is passed to the output:
the useful (motion-driving) component of the coupler force is proportional to
$\sin\mu$, while the wasted (bearing-loading) component scales with $\cos\mu$.

Good design keeps $\mu$ in the range $40^\circ \le \mu \le 140^\circ$; values
near $0^\circ$ or $180^\circ$ cause large bearing forces, poor mechanical
advantage, and risk of locking.

```plot
{"title": "Force-transmission effectiveness vs transmission angle", "xLabel": "transmission angle (rad)", "yLabel": "effectiveness ~ sin(mu)", "xRange": [0, 3.1416], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "sin(x)", "label": "useful component ~ sin(mu)", "color": "#2563eb"}]}
```

**Mechanical advantage** (MA) of a linkage is the ratio of output torque to input
torque. By virtual work, with no friction, $T_{in}\,\omega_{in} =
T_{out}\,\omega_{out}$, so

$$\mathrm{MA} = \frac{T_{out}}{T_{in}} = \frac{\omega_{in}}{\omega_{out}}$$

MA becomes very large near a **toggle** (dead-center) position where the output
velocity ratio approaches zero — exploited in clamps, crushers and toggle
presses to multiply force, at the cost of motion.

**Next:** distinguishing kinematics from kinetics (dynamics).
