
# Actuators: moving the world

An **actuator** converts a control signal (usually electrical) into physical action — force, torque or displacement. The mechatronic staples:

- **DC motor** — torque $\tau=k_t\,i$ proportional to current; back-EMF $e=k_e\,\omega$ opposes motion. Simple, fast, needs a driver and feedback for precise position.
- **Stepper motor** — moves in fixed steps; open-loop positioning without an encoder, at the cost of possible step loss under overload.
- **Servo (RC/industrial)** — a motor plus built-in position feedback.
- **Solenoid** — on/off linear pull.
- **Pneumatic/hydraulic** — high force-to-weight, but compressible/heavy.
- **Piezo / shape-memory** — tiny, precise, niche.

Few loads can be driven directly, so an actuator is usually paired with a **driver** (H-bridge, stepper driver, ESC) that switches the power supply, and often a **transmission** (gearbox, lead screw, belt) that trades speed for torque by ratio $n$: $\tau_{out}=n\,\tau_{in}$, $\omega_{out}=\omega_{in}/n$.

```mermaid
flowchart LR
  C[Controller PWM] --> D[Driver / H-bridge]
  D --> M[Motor]
  M --> G[Gearbox ratio n]
  G --> L[Load]
```

```plot
{"title": "DC motor torque-speed curve", "xLabel": "speed (rad/s)", "yLabel": "torque (Nm)", "xRange": [0,100], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1 - 0.01*x", "label": "tau = tau_stall (1 - w/w_noload)", "color": "#dc2626"}]}
```

**Next:** check what you have learned.
