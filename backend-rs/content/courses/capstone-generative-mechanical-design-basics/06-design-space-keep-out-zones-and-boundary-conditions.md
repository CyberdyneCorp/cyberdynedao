
# Design space, keep-out zones and boundary conditions

The optimizer can only place material where you let it. You define three regions:

- **Design space** — the volume the optimizer may fill or empty.
- **Preserve / keep-in regions** — geometry that must stay (bolt bosses, bearing
  seats, mating faces). These are *frozen*.
- **Keep-out / obstacle regions** — volumes that must stay empty (clearance for a
  shaft, a neighbouring part, a tool path).

**Boundary conditions** anchor the physics: where the part is **fixed**
(supports) and where **loads** are applied. Get these wrong and the optimizer
solves the wrong problem perfectly.

```mermaid
flowchart LR
  DS["Design space (fillable)"] --> OPT["Optimizer"]
  KI["Keep-in: bosses, seats"] --> OPT
  KO["Keep-out: clearances"] --> OPT
  BC["Boundary conditions: fixed + loads"] --> OPT
  OPT --> SHAPE["Material only on load paths"]
```

A larger design space gives the optimizer more freedom and usually a lighter
result, but it must respect the build envelope and keep-outs. A common beginner
error is too small a design space, which forces material into inefficient layouts.

The fixed supports define the **load path** — the chain of material connecting
loads to ground. Topology optimization is, intuitively, the search for the
lightest load path that meets every requirement.

**Next:** why optimized parts look organic.
