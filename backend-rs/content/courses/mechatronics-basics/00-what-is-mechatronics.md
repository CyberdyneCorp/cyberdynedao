
# What is mechatronics?

**Mechatronics** is the synergistic integration of **mechanical** engineering, **electronics**, **control** theory and **computer** science to design smart products and systems. The word, coined at Yaskawa Electric in 1969, captures something more than the sum of its parts: a stepper-driven 3D printer, an anti-lock brake, a quadcopter and a camera autofocus are all mechatronic because intelligence is embedded where mechanics meets electronics.

The defining idea is the **closed loop**: a sensor measures the physical world, a controller (usually a microcontroller running software) decides, and an actuator acts back on the world. This feedback lets a cheap, imperfect mechanism behave precisely — the controller compensates for friction, backlash and disturbance in real time, replacing expensive precision hardware with software.

```mermaid
flowchart LR
  P[Mechanical system] --> S[Sensor]
  S --> C[Controller / MCU]
  C --> A[Actuator]
  A --> P
```

Compared with a purely mechanical design, the mechatronic approach moves complexity from hardware into software, lowering cost and raising flexibility — a firmware update can change behaviour with no new parts. The trade is that you must now reason across four disciplines at once.

```plot
{"title": "Settling of a feedback-controlled position", "xLabel": "t (s)", "yLabel": "position", "xRange": [0,8], "yRange": [0,1.3], "grid": true, "functions": [{"expr": "1 - exp(-0.7*x)*cos(2*x)", "label": "closed-loop response", "color": "#2563eb"}]}
```

**Next:** the four domains and where each contributes.
