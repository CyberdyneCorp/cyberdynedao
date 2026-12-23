
# What is a multibody system?

A **multibody system (MBS)** is a collection of rigid (or flexible) bodies linked by **joints** and acted on by **forces**. A car suspension, a robot arm, an engine crank-slider, a wind-turbine drivetrain — all are multibody systems. Multibody dynamics is the discipline that predicts how such an assembly *moves* over time given its geometry, masses, joints and applied loads.

It sits between two simpler worlds. A single particle (Engineering Dynamics) has no orientation; a single rigid body has six degrees of freedom (DOF) in 3D — three translations, three rotations. Connect many bodies with joints and you get a constrained system whose motion is the heart of this track.

The deliverable of a simulation is a time history: positions, velocities, accelerations of every body, plus the **reaction forces** in each joint. Engineers use it to size bearings, check clearances, tune ride comfort and verify a robot reaches its target without collision.

```mermaid
flowchart LR
  A[Bodies: mass, inertia, geometry] --> D[Multibody model]
  B[Joints: constraints] --> D
  C[Forces: gravity, springs, motors] --> D
  D --> E[Equations of motion]
  E --> F[Simulation: positions, velocities, reactions over time]
```

```plot
{"title": "DOF of a chain of free bodies (3D, before joints)", "xLabel": "number of bodies", "yLabel": "degrees of freedom", "xRange": [1,8], "yRange": [0,48], "grid": true, "functions": [{"expr": "6*x", "label": "6 per free rigid body", "color": "#2563eb"}]}
```

**Next:** the rigid body and how we describe its pose.
