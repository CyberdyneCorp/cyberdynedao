
# The brushed DC motor

The **brushed DC motor** is the simplest electric actuator to understand. A
mechanical commutator (brushes on a segmented ring) automatically switches
current in the rotor windings so the produced torque always pushes the rotor
forward. Apply more voltage and it spins faster; load it harder and it draws
more current.

Its steady-state behaviour comes from the voltage equation. Ignoring inductance
at steady speed:

$$V = i R + k_e \omega$$

Combined with $\tau = k_t i$, this gives the **torque-speed line**: torque is
maximum (the *stall torque*) at zero speed, and speed is maximum (the
*no-load speed*) at zero torque. The line is straight, with slope set by winding
resistance.

```plot
{"title": "DC motor torque-speed line", "xLabel": "speed (krpm)", "yLabel": "torque (N*m)", "xRange": [0,4], "yRange": [0,1], "grid": true, "functions": [{"expr": "0.9 - 0.225*x", "label": "torque vs speed", "color": "#2563eb"}]}
```

Key facts that fall out of this line:

- **Stall torque** ($\omega=0$) is set by $V/R$ and can be huge — and the
  current $V/R$ can burn the windings, so stall is a thermal limit.
- **Maximum mechanical power** occurs at roughly *half* the no-load speed and
  *half* the stall torque.
- Speed control is easy: change the applied voltage (in practice via PWM).

Brushes wear and arc, limiting life and creating EMI, which is exactly why
brushless machines exist.

**Next:** servo motors and closed-loop control.
