# Goedel's incompleteness & undecidable truths

Five years *before* Turing, in 1931, Kurt Goedel delivered the first crushing
blow to Hilbert's dream — from inside mathematics itself.

**Goedel's first incompleteness theorem:** any formal system that is powerful
enough to describe basic arithmetic, and is **consistent** (never proves a
contradiction), must be **incomplete** — there are true statements it can
**neither prove nor disprove**.

His method, again, is self-reference. Goedel found a way to encode statements
about the system *as numbers inside the system* (Goedel numbering), and built a
sentence that effectively says:

> "This statement has no proof."

```mermaid
flowchart TD
    G["G: 'I am not provable'"] --> Q{"Is G provable?"}
    Q -->|"yes -> we proved a falsehood"| C1["system is UNSOUND"]
    Q -->|"no -> then G is true but unprovable"| C2["system is INCOMPLETE"]
    style C2 fill:#fff0e8
```

If the system could prove `G`, then `G` (which says it's unprovable) would be
false — so the system proves falsehoods. To stay consistent, it must **not**
prove `G` — but then `G` is true and unprovable. Truth outruns proof.

**Second incompleteness theorem:** such a system also cannot prove **its own
consistency**. You can never fully certify the foundations from the inside.

The landscape of statements therefore splits into three regions, not two:

```mermaid
flowchart LR
    S["A statement in the system"] --> P["Provable<br/>(theorems)"]
    S --> R["Refutable<br/>(negation is a theorem)"]
    S --> I["Independent<br/>(neither provable nor refutable)"]
    style I fill:#ffe8e8
```

That third region is real and inhabited. The most famous resident is the
**Continuum Hypothesis** (about the sizes of infinite sets): Goedel and Cohen
showed it is **independent** of the standard axioms of set theory (ZFC). You can
add it *or* its negation and get a perfectly consistent mathematics. The axioms
simply do not decide it.

Goedel (truths that can't be proved) and Turing (problems that can't be decided)
are two faces of the same coin: **the mechanical, finite nature of proof and
computation cannot capture the full, infinite richness of mathematical truth.**
