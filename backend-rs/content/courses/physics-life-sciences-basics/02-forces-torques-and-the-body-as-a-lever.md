
# Forces, torques and the body as a lever

Muscles, bones and joints form systems of **levers**. A torque is
$\tau = r\,F\sin\theta$, the product of force, the distance from the pivot, and
the angle. Static equilibrium requires both the net force and the net torque to
vanish: $\sum F = 0$ and $\sum \tau = 0$.

Most skeletal joints are **third-class levers**: the muscle (effort) attaches
between the joint (fulcrum) and the load. Holding a mass in your hand, the biceps
inserts only a few centimetres from the elbow while the load sits ~30 cm away.
Balancing torques means the biceps must pull with a force many times the weight
held — the body trades force for **speed and range of motion**.

This is why a 5 kg weight can demand a 200 N muscle force: the short moment arm
of the muscle is its price for a large, fast hand displacement.

```plot
{"title": "Required muscle force vs load (third-class lever)", "xLabel": "load (kg)", "yLabel": "muscle force (N)", "xRange": [0, 10], "yRange": [0, 600], "grid": true, "functions": [{"expr": "58*x", "label": "F_muscle (arm ratio 6:1)", "color": "#2563eb"}]}
```

The line's steep slope is the mechanical *disadvantage* in force that buys
mechanical *advantage* in motion.

**Next:** energy, work and the power of metabolism.
