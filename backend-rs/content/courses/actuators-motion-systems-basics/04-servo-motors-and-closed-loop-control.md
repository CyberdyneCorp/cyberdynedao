
# Servo motors and closed-loop control

A **servo motor** is not a distinct motor technology — it is any motor (often a
PMSM or brushed DC) wrapped in a feedback loop that forces the shaft to track a
commanded position, velocity or torque. The defining ingredient is a **feedback
sensor** (encoder or resolver) and a controller that drives the error to zero.

Servo control is almost always organized as **cascaded loops**: an outer
position loop commands an inner velocity loop, which commands an innermost
current (torque) loop. The inner loops must be much faster than the outer ones
for the cascade to be stable.

```mermaid
flowchart LR
    P[Position cmd] --> PC[Position ctrl]
    PC --> VC[Velocity ctrl]
    VC --> CC[Current ctrl]
    CC --> AMP[Amplifier] --> M[Motor]
    M -- encoder --> PC
    M -- encoder --> VC
    M -- current sense --> CC
```

A typical position loop uses a PID controller. Its closed-loop response can be
shaped to be fast yet well-damped; an under-damped servo overshoots and rings,
while an over-damped one is sluggish:

```plot
{"title": "Servo step response (under- vs well-damped)", "xLabel": "time (s)", "yLabel": "position", "xRange": [0,6], "yRange": [0,1.6], "grid": true, "functions": [{"expr": "1 - exp(-0.7*x)*cos(2*x)", "label": "under-damped", "color": "#dc2626"}, {"expr": "1 - exp(-2*x)*(1+2*x)", "label": "critically damped", "color": "#16a34a"}]}
```

Servos shine where you need accurate, repeatable positioning under varying load
— robot joints, CNC axes, camera gimbals.

**Next:** stepper motors and open-loop indexing.
