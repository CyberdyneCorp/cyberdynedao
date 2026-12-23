
# Kinematics versus kinetics

Machine dynamics splits into two complementary problems:

- **Kinematics** studies motion *geometrically* — position, velocity and
  acceleration — without asking what causes it. Inputs are link geometry and the
  driving motion; outputs are displacements and their time derivatives.
- **Kinetics** (often loosely "dynamics") relates the **forces and torques** to
  the resulting motion through Newton-Euler or Lagrange equations, using link
  masses and inertias.

```mermaid
flowchart LR
  GEOM["Link geometry + input motion"] --> KIN["Kinematics: position, velocity, acceleration"]
  KIN --> KINETICS["Kinetics: forces, torques, inertia"]
  KINETICS --> DESIGN["Bearing loads, driving torque, sizing"]
```

A classic result is the **inertia force**: a link of mass $m$ whose center of
mass accelerates at $a$ experiences an effective d'Alembert force $F = -m\,a$ that
must be reacted by the joints. In a slider-crank running at speed, these inertia
forces grow with the *square* of crank speed, $\propto \omega^2$:

```plot
{"title": "Peak piston inertia force vs engine speed (~ omega^2)", "xLabel": "crank speed omega (normalized)", "yLabel": "inertia force (normalized)", "xRange": [0, 4], "yRange": [0, 16], "grid": true, "functions": [{"expr": "x^2", "label": "F ~ m r omega^2", "color": "#dc2626"}]}
```

This is why high-speed machinery must be **balanced**: the unbalanced inertia
forces, not the static loads, often dominate bearing wear and vibration.

**Next:** test your grasp of mechanisms, mobility and the four-bar.
