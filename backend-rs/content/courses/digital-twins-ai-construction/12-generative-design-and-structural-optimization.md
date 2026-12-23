# Generative design and structural optimization

In traditional design the engineer proposes a form and then analyzes it.
**Generative design** flips this: you state the **goals and
constraints**, and the computer generates and evaluates many candidate
designs, searching for ones that satisfy the rules while optimizing an
objective.

The ingredients:

- **Objective** - what to minimize or maximize (material mass, cost,
  embodied carbon, deflection).
- **Constraints** - what must hold (stress below allowable, deflection
  limits, clearances, buildability, code requirements from Eurocode / ACI
  / NBR).
- **Variables** - what the algorithm may change (member sizes, geometry,
  topology, layout).
- **Search** - an optimization method (gradient-based, genetic algorithms)
  or **topology optimization**, which removes material from lightly
  stressed regions to find an efficient load path.

```mermaid
graph LR
    GOAL["Objectives and constraints"] --> GEN["Generate candidate designs"]
    GEN --> SIM["Simulate FEA stress and deflection"]
    SIM --> SCORE["Score against objective"]
    SCORE --> SEL["Select and vary best"]
    SEL --> GEN
    SCORE --> OUT["Optimized design set"]
    OUT --> ENG["Engineer chooses and verifies"]
```

A minimal optimization statement makes the idea concrete - sizing a
member to minimize mass while respecting a stress limit:

```text
minimize    mass(A) = rho * L * A
subject to  sigma(A) = P / A  <=  sigma_allow
            A >= A_min

Given P = 500 kN, sigma_allow = 165 MPa:
  A_required = P / sigma_allow
             = 500e3 N / 165e6 Pa
             = 3.03e-3 m^2  = 3030 mm^2

The optimizer drives A toward this active constraint - the smallest
section that still passes - instead of an over-conservative guess.
```

Two things to hold onto:

- **The computer proposes; the engineer disposes.** Generative design
  explores far more options than a human could, but a candidate is only a
  proposal. It must be verified against the full code, constructability,
  and context before it is real.
- **Garbage constraints, garbage designs.** The optimizer will happily
  exploit a missing constraint (an unbuildable shape, an ignored load
  case). Getting the constraints and load cases right is the engineering.

Remember: generative design turns the engineer into the author of the
*problem* - objectives and constraints - and lets the machine search the
solution space, which the engineer then verifies.
