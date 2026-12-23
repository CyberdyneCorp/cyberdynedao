
# Free-body diagrams & support reactions

The **free-body diagram (FBD)** is the single most important skill in statics.
You isolate one body, "cut" it free from its surroundings, and replace every
contact and support with the **force(s)** it exerts. Then equilibrium equations
can be written about that body alone.

Each support type constrains motion and so supplies specific reactions:

| Support | Reactions |
|---|---|
| Roller / smooth surface | 1 force, normal to surface |
| Pin / hinge | 2 force components ($R_x$, $R_y$) |
| Fixed (built-in) support | 2 forces + 1 moment |
| Cable | tension along the cable only |

The count of unknown reactions versus available equations decides whether a
problem is **statically determinate** (solvable with statics alone) or
indeterminate.

```mermaid
flowchart TB
  A["Choose the body to isolate"] --> B["Remove supports & contacts"]
  B --> C["Add applied loads + weight"]
  C --> D["Add reaction force per support type"]
  D --> E["Label geometry, angles, distances"]
  E --> F["Ready: write equilibrium equations"]
```

A common error is forgetting that a pin gives **two** unknowns while a roller
gives only one. Count carefully: a simply supported beam (one pin, one roller)
has three reaction unknowns, matching the three planar equilibrium equations —
determinate.

**Next:** the equilibrium of a particle, the simplest equilibrium problem.
