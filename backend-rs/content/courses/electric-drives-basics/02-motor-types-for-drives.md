# Motor types for drives

Different motors trade off cost, control complexity and performance.

**DC motor** — torque is set directly by armature current, $\tau = k_t\, i_a$,
and back-EMF $e = k_e\,\omega$ rises with speed. Dead simple to control (one
current loop), but the mechanical **commutator and brushes** wear out.

**Induction motor (IM)** — rugged, cheap, brushless. A rotating stator field
drags the rotor along at a **slip** below synchronous speed. The workhorse of
industry, but its rotor quantities are not directly accessible, so control is
harder.

**Permanent-magnet synchronous (PMSM) / brushless DC (BLDC)** — magnets on the
rotor give the highest torque density and efficiency; the rotor turns exactly in
step with the stator field. Needs **rotor position** feedback and electronic
commutation, but dominates servos, robotics and EV traction.

| Motor | Brushes | Control effort | Typical use |
|-------|---------|----------------|-------------|
| DC | yes | low | legacy, simple |
| Induction | no | medium | pumps, fans, conveyors |
| PMSM / BLDC | no | high | servos, EV, robotics |

The choice fixes everything downstream — the converter, the sensors and the
control algorithm.

**Next:** how a motor's torque varies with speed, and matching it to a load.
