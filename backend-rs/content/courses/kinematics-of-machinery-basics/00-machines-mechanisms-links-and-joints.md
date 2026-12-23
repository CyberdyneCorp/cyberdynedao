
# Machines, mechanisms, links and joints

A **mechanism** is an assembly of rigid bodies connected by joints so that one
input motion produces a constrained, predictable output motion. A **machine** is
a mechanism (or set of mechanisms) that also transmits significant **force and
power** to do useful work. The bodies are called **links**; the connections are
**kinematic pairs** (joints).

Links are counted by how many joints they carry: a *binary* link has two, a
*ternary* link three, and so on. The fixed link is the **frame** or ground.
Joints are classified by the relative motion they permit and how many degrees of
freedom (DOF) they remove.

```mermaid
flowchart TB
  J["Kinematic pairs"] --> LOWER["Lower pairs (surface contact)"]
  J --> HIGHER["Higher pairs (line/point contact)"]
  LOWER --> R["Revolute R - 1 DOF"]
  LOWER --> P["Prismatic P - 1 DOF"]
  LOWER --> C["Cylindrical C - 2 DOF"]
  HIGHER --> CAM["Cam/follower"]
  HIGHER --> GEAR["Gear teeth"]
```

A **revolute** (pin) joint allows pure rotation; a **prismatic** (slider) allows
pure translation. Both are *lower pairs* with surface contact and one DOF.
Cam-follower and gear contacts are *higher pairs* with line or point contact.

The simplest useful closed chain is the **four-bar linkage**: ground, crank,
coupler and rocker joined by four revolutes. Almost every planar mechanism you
will study is built from these elements.

**Next:** counting degrees of freedom with the mobility equation.
