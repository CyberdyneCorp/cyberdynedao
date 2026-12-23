
# Anatomy of a robot manipulator

A **robot manipulator** is an open kinematic chain of rigid **links** connected
by **joints**, with a **base** at one end and an **end-effector** (gripper, weld
torch, tool) at the other. The controller commands the joints; the geometry of
the chain decides where the tool ends up.

Almost every industrial joint is one of two kinds:

- **Revolute (R)** — a hinge that rotates about an axis; its variable is an
  angle $\theta$.
- **Prismatic (P)** — a slider that translates along an axis; its variable is a
  displacement $d$.

A robot is named by its first joints: an **RRR** articulated arm, an **RRP**
SCARA, a **PPP** Cartesian gantry. Each independent joint adds one **degree of
freedom (DoF)**. To reach an arbitrary position *and* orientation in 3-D space
you need **six** DoF — three to place the wrist, three to orient the tool.

```mermaid
flowchart LR
    BASE[Base] --> J1[Joint 1] --> L1[Link 1] --> J2[Joint 2]
    J2 --> L2[Link 2] --> J3[Joint 3] --> WR[Wrist] --> EE[End-effector / tool]
```

The chain of joint variables $q = (q_1,\dots,q_n)$ is the **configuration**; the
tool's position and orientation is the **pose**. Everything in this course is
about the map between the two.

**Next:** the common industrial robot morphologies.
