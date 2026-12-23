# The basics of logic & formal systems

Computation and logic are two sides of one coin. To talk about what can be
*proved* or *decided*, we need the basics of formal logic.

**Propositional logic** deals with statements that are true or false, combined
with connectives: AND, OR, NOT, IMPLIES. Their meaning is fixed by **truth
tables**:

| `A` | `B` | `A AND B` | `A OR B` | `A IMPLIES B` |
|---|---|---|---|---|
| T | T | T | T | T |
| T | F | F | T | F |
| F | T | F | T | T |
| F | F | F | F | T |

**Predicate logic** adds *quantifiers* — "for all" and "there exists" — so we can
state things like "for all programs p, p halts on input 0". This extra power is
exactly what lets us phrase deep questions about all programs at once.

A **formal system** is a game played with symbols. It has:

- **axioms** — statements accepted without proof,
- **inference rules** — mechanical ways to derive new statements from old ones,
- **theorems** — everything you can reach by applying the rules to the axioms.

```mermaid
flowchart TD
    AX["Axioms<br/>(starting truths)"] --> IR["Inference rules<br/>(mechanical steps)"]
    IR --> TH["Theorems<br/>(everything derivable)"]
    IR --> IR
    style AX fill:#e8f0ff
    style TH fill:#e8ffe8
```

The crucial insight: **a proof is a computation, and a formal system is a kind of
machine.** Deriving a theorem is just applying rules step by step — exactly the
sort of finite, mechanical process a Turing machine can do. So "is there an
algorithm to decide truth?" and "can this formal system prove every truth?" turn
out to be the *same question* wearing different clothes.

Two properties we want from a formal system:

- **Soundness** — it only ever proves things that are actually true.
- **Completeness** — it can prove *every* true statement (in its language).

Hilbert wanted a system for all of mathematics that was sound, complete, and
**decidable** (a machine could check any statement). It sounds reasonable. The
next three lessons show, one devastating result at a time, that you **cannot
have all of it**. Logic itself sets the limits of computation.
