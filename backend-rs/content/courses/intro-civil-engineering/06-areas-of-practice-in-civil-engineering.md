# Areas of practice in civil engineering

Civil engineering is too broad for one person to master entirely, so it
divides into **areas of practice** that specialise while sharing the same
foundations of mechanics, materials and mathematics. The main ones:

- **Structures** - the skeleton that carries loads: beams, columns,
  slabs, frames, bridges. The structural engineer proves the structure
  will not collapse (strength, the **ultimate limit state**) and will not
  deform or crack unacceptably in use (the **serviceability limit state**).
- **Geotechnics** - soil and rock: foundations, retaining walls,
  embankments, slope stability, tunnels. Everything rests on the ground,
  and the ground is the most variable material an engineer meets.
- **Hydraulics and sanitation** - water in motion and at rest: supply
  networks, drainage, sewage collection and treatment, dams, flood
  control. It protects public health and manages the water cycle.
- **Transportation** - moving people and goods: road and railway
  geometry, pavements, traffic, airports, ports and the logistics of
  networks.
- **Construction management** - turning a design into a finished work on
  budget and on time: planning, scheduling, cost control, procurement,
  quality and safety on site.

These areas interlock. A single **bridge** needs structures (the deck and
piers), geotechnics (the foundations), hydraulics (the river it crosses),
transportation (the road it carries) and construction management (to
build it) - all cooperating.

A worked micro-example from structures - the bending strength that sizes
a beam:

```text
Section modulus and bending stress
----------------------------------
Bending stress:   sigma = M / W
Section modulus (rectangle):  W = b * h^2 / 6

Example: a beam with b = 0.20 m, h = 0.50 m, moment M = 60 kN*m
  W = 0.20 * 0.50^2 / 6 = 0.00833 m^3
  sigma = 60 / 0.00833 = 7200 kPa = 7.2 MPa
Compare 7.2 MPa against the material's allowable stress to check it.
----------------------------------
```

```mermaid
graph TD
    CE["Civil engineering"] --> STR["Structures"]
    CE --> GEO["Geotechnics"]
    CE --> HYD["Hydraulics and sanitation"]
    CE --> TRA["Transportation"]
    CE --> MAN["Construction management"]
    STR --> BRIDGE["A bridge needs all of them"]
    GEO --> BRIDGE
    HYD --> BRIDGE
    TRA --> BRIDGE
    MAN --> BRIDGE
```

Remember: the areas specialise but never work alone - real projects
demand several of them at once, coordinated into one solution.
