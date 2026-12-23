
# From brief to requirements and load cases

A brief such as *"a lighter engine-mount bracket"* is not yet solvable. You must
translate it into **measurable requirements** and a set of **load cases** the
optimizer and FEA can act on. Good requirements are verifiable: a number, a unit
and a direction (minimise / must-not-exceed).

| Requirement | Example value |
|---|---|
| Max mass | $\le 180$ g |
| Max deflection at load point | $\le 0.5$ mm |
| Factor of safety on yield | $\ge 2.0$ |
| Bolt pattern (keep-out) | 4 × M6, fixed |
| Build envelope | $120 \times 80 \times 60$ mm |

A **load case** is a specific combination of forces, moments and supports the
part must survive: e.g. *1.5 kN downward at the boss + clamped bolt holes*. Real
parts have several (static, braking, vibration), and the optimizer must satisfy
all of them at once.

```mermaid
flowchart TB
  B["Brief: lighter bracket"] --> F["Functional: carry 1.5 kN"]
  B --> P["Performance: < 0.5 mm deflection"]
  B --> C["Constraints: bolts, envelope, material"]
  F --> LC["Load cases"]
  P --> LC
  C --> LC
```

The load magnitude scales the required cross-section. For a simple tensile member
the stress is $\sigma = F/A$, so doubling the force doubles the area you need at
constant stress — a first sanity check on whether the brief is even feasible.

**Next:** stiffness versus strength — two requirements that pull differently.
