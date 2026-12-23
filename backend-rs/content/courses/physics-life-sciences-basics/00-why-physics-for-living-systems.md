
# Why physics for living systems

Living organisms are not exempt from physics — they are exquisite physical
machines operating under the same conservation laws as everything else. What
makes biophysics distinctive is **scale** and **noise**: a bacterium swims in a
world dominated by viscosity, a protein folds while being kicked by thermal
collisions, and your eye can detect a handful of photons.

A first tool is the **order-of-magnitude estimate**. Before any equation, ask:
how big, how fast, how much energy? The thermal energy scale $k_B T \approx
4.1 \times 10^{-21}$ J at body temperature sets the "currency" against which
molecular events are measured — a bond worth a few $k_B T$ is fragile, one worth
$20\,k_B T$ is stable.

A second tool is **dimensional analysis**: checking that units balance catches
most errors and often reveals scaling laws. Metabolic rate, for instance, scales
roughly as body mass to the $3/4$ power (Kleiber's law) across many orders of
magnitude.

```mermaid
flowchart LR
  A[Physical law] --> B[Scale & units]
  B --> C[Order-of-magnitude estimate]
  C --> D[Biological prediction]
  D --> E[Compare to data]
  E --> A
```

We will return to $k_B T$, scaling and estimation constantly.

**Next:** forces, torques and the lever mechanics of the body.
