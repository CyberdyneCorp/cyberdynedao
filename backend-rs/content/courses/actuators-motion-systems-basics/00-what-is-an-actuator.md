
# What is an actuator?

An **actuator** is the component that converts a control signal and a power
source into physical motion or force. In a motion system it is the muscle: the
controller decides *what* should move, the actuator makes it happen. Electric
actuators dominate factory automation and robotics because they are clean,
precise and easy to command.

Every electric actuator obeys two coupled relations. Electrically, applied
voltage drives current through the windings; mechanically, that current produces
torque $\tau = k_t i$, and the spinning rotor generates a back-EMF
$e = k_e \omega$ that opposes the supply. These two constants ($k_t$ in
N·m/A and $k_e$ in V·s/rad) are numerically equal in SI units for an ideal
machine.

We classify electric actuators by how they are commutated and controlled:

```mermaid
flowchart TB
    A[Electric actuators] --> B[Brushed DC]
    A --> C[Brushless: BLDC / PMSM]
    A --> D[Stepper]
    A --> E[Servo motor + drive]
    C --> F[Trapezoidal BLDC]
    C --> G[Sinusoidal PMSM]
    E --> H[Closed-loop position / velocity / torque]
```

The right actuator depends on the task: smooth high-speed motion, precise
indexing, or holding a heavy load still. The rest of this course builds the
intuition to choose well.

**Next:** the brushed DC motor and its torque-speed line.
