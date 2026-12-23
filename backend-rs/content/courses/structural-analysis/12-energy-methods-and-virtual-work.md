# Energy methods and virtual work

So far we have found forces. But structures must also satisfy
**serviceability** - deflections limited (NBR 6118 caps beam deflection
near L/250, Eurocode similarly) so floors do not sag and finishes do not
crack. **Energy methods** are the elegant, general way to compute a specific
deflection or rotation, and they are the conceptual bridge to indeterminate
analysis.

The workhorse is the **principle of virtual work** (unit-load method). To
find the displacement at a point in a chosen direction:

1. Solve the **real** structure for its internal forces under the actual
   loads (for beams and frames, the moment M along each member).
2. Apply a **virtual unit load** (1) at the point, in the direction of the
   wanted displacement, and solve for its internal forces (m).
3. The external virtual work equals the internal virtual work:

```text
   1 * delta  =  integral over the structure of ( m * M / EI ) dx      (bending)

   For trusses (axial only):
   1 * delta  =  sum over members of ( n * N * L ) / (A*E)

   where  N, M = real member forces      (from step 1)
          n, m = forces from the unit load (from step 2)
```

The virtual load is a mathematical probe: it does no real work, it simply
extracts the deflection you asked about. **Castigliano's second theorem** is
the sibling statement: the deflection at a load equals the partial
derivative of total strain energy with respect to that load,
`delta = dU/dP`.

```mermaid
graph TD
    REAL["Real loads, solve M or N"] --> COMBINE["Combine m times M over EI"]
    UNIT["Virtual unit load at the point"] --> LITTLE["Solve virtual m or n"]
    LITTLE --> COMBINE
    COMBINE --> INTEG["Integrate along members"]
    INTEG --> DELTA["Deflection or rotation delta"]
    DELTA --> CHECK["Check against code limit L over 250"]
```

**Worked example - tip deflection of a cantilever.** A cantilever of length
L carries a point load P at the free end. We want the vertical deflection at
the tip.

```text
Measure x from the free end.
Real moment from P:            M(x) = -P * x
Virtual unit load (1) at tip:  m(x) = -1 * x = -x

1 * delta = integral 0..L of ( m * M / EI ) dx
          = (1/EI) integral 0..L of ( (-x)(-P x) ) dx
          = (P/EI) integral 0..L of x^2 dx
          = (P/EI) * (L^3 / 3)

delta_tip = P*L^3 / (3*EI)     (the standard cantilever result - confirmed)
```

The power of virtual work is its **generality**: the same recipe handles
beams, frames and trusses, point loads, distributed loads, even temperature
and support settlement. And it is exactly the machinery the force method
uses next to solve indeterminate structures.
