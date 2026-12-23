
# The manufacturing process families

Manufacturing turns raw material into finished parts. Almost every process
belongs to one of five families: **casting/molding** (pour or inject liquid into
a cavity), **forming/deformation** (plastically reshape solid material),
**machining/material removal** (cut away unwanted material), **joining**
(weld, braze, fasten, bond), and **additive/finishing** (build up layers, or
improve surfaces). Choosing among them depends on geometry, material, tolerance,
production volume and cost.

A useful first split is whether mass is *conserved*, *added*, or *removed*.
Casting and forming conserve mass and waste little material; machining removes
mass (high scrap, but excellent tolerance); additive adds mass layer by layer.

```mermaid
flowchart LR
  R[Raw material] --> C[Casting / Molding]
  R --> F[Forming / Deformation]
  R --> M[Machining / Removal]
  R --> A[Additive]
  C --> J[Joining & Assembly]
  F --> J
  M --> J
  A --> J
  J --> P[Finished product]
```

As volume rises, processes with high tooling cost but low per-part cost
(casting, forming) win; for one-off or prototype parts, machining and additive
dominate because they need little dedicated tooling.

**Next:** how molten metal fills a mold.
