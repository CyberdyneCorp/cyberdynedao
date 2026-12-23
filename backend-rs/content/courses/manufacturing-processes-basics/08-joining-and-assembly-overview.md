
# Joining and assembly overview

Few products are a single part; most are assemblies joined by **welding**
(fusion or solid-state), **brazing/soldering** (a lower-melting filler wets the
joint without melting the base), **adhesive bonding**, or **mechanical
fastening** (bolts, rivets, snap-fits). Joints are classified as *permanent*
(weld, rivet, adhesive) or *removable* (bolt, screw).

Fusion welding melts the base metals together, creating a **fusion zone** and a
surrounding **heat-affected zone (HAZ)** whose microstructure — and often
strength — is altered by the thermal cycle. The heat input per unit length,

$$H = \frac{\eta\,V I}{v}$$

(arc efficiency $\eta$, voltage $V$, current $I$, travel speed $v$), governs
penetration, HAZ size and residual stress.

```mermaid
flowchart TB
  J[Joining] --> P[Permanent]
  J --> R[Removable]
  P --> W[Welding]
  P --> B[Brazing / Soldering]
  P --> A[Adhesive bonding]
  R --> F[Bolts / Screws]
  R --> S[Snap-fits]
```

Choosing a method trades strength, sealing, disassembly, cost and material
compatibility: welding suits load-bearing steel structures; adhesives join
dissimilar or thin materials and spread stress; bolts allow service and
disassembly.

**Next:** match each process to the right part.
