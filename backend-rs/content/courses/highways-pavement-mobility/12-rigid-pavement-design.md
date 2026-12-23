# Rigid pavement design

A **rigid pavement** is a **Portland cement concrete (PCC)** slab resting
on a base and subgrade. Unlike flexible pavement, it carries load by
**bending as a stiff plate** - the slab's own flexural strength spreads
the wheel load over a wide area, so the subgrade sees very low stress. The
concrete does the structural work; the layers below mainly provide uniform
support.

The subgrade support is expressed as the **modulus of subgrade reaction k**
(pressure per unit deflection, in MPa/m or pci) - think of the soil as a
bed of springs under the slab.

## Where the slab is weakest

Concrete is strong in compression but weak in tension, and a load bends
the slab, putting the bottom (or top) in tension. Critical stress depends
on **where** the wheel sits:

- **Interior** loading - lowest stress.
- **Edge** loading - higher.
- **Corner** loading - most critical; the slab is least supported there.

Westergaard's classic edge-stress form shows what matters:

```text
Slab edge stress (schematic Westergaard form):

           P
   sigma = --- x f( l / b )         l = radius of relative stiffness
           h^2

   l = [ E h^3 / (12 (1 - v^2) k) ] ^ 0.25

  P = wheel load, h = slab thickness, E,v = concrete properties,
  k = subgrade reaction

Key lever: stress falls with the SQUARE of slab thickness h.
Doubling nothing else, going from 200 mm to 250 mm slab cuts the
critical stress by roughly (200/250)^2 = 0.64 -> a 36% reduction.
```

The slab is proportioned so this critical stress stays safely below the
concrete **flexural strength (modulus of rupture)** under the design number
of load repetitions (fatigue).

## Joints - the defining detail

Concrete shrinks and expands, so rigid pavements are divided into slabs by
**joints**: **contraction** joints (control where cracks form),
**expansion** joints, and **construction** joints. Load is carried across
joints by **dowel bars** (smooth, for load transfer) and slabs are tied
laterally with **tie bars**.

```mermaid
graph TD
    SLAB["Concrete slab as stiff plate"] --> BEND["Bends and spreads load"]
    BEND --> SUBG["Low stress on subgrade k"]
    LOAD["Wheel position"] --> INT["Interior lowest stress"]
    LOAD --> EDGE["Edge higher stress"]
    LOAD --> CORNER["Corner most critical"]
    SLAB --> JOINTS["Joints and dowels control cracking"]
```

Remember: the rigid slab spreads load by bending, corner and edge loading
govern, thickness cuts stress with its square, and joints with dowels
manage the inevitable movement.
