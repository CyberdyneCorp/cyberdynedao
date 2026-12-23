# Rice's theorem, program equivalence & Busy Beaver

The Halting Problem isn't a lone exception. Undecidability is *everywhere* once
you ask about what programs **mean**.

**Rice's theorem** generalises the bad news dramatically:

> *Every* non-trivial **semantic** property of a program is undecidable.

"Semantic" means a property of the program's behaviour (what it computes), not
its text. "Non-trivial" means some programs have it and some don't. So there is
**no general algorithm** to decide questions like:

- "Does this program ever output a negative number?"
- "Does this program compute the same function as that one?"
- "Is this program free of infinite loops?"

```mermaid
flowchart TD
    Q["A question about a program"] --> A{"Is it about syntax<br/>(the text) or semantics<br/>(the behaviour)?"}
    A -->|"syntax: 'does it contain goto?'"| D["decidable"]
    A -->|"semantics + non-trivial"| U["UNDECIDABLE<br/>(Rice's theorem)"]
```

**Program equivalence** — "do these two programs do exactly the same thing on
all inputs?" — is the classic victim. It is undecidable in general, which is why
compiler optimisation, refactoring tools, and formal verification can never be
*perfect* in full generality; they prove what they can and give up safely on the
rest.

Now meet the strangest creature in computability: the **Busy Beaver** function,
`BB(n)`.

> Among all `n`-state Turing machines that eventually halt (on a blank tape),
> `BB(n)` is the **largest number of steps** any of them runs before stopping.

`BB(n)` is **uncomputable** — and not by a little. It grows faster than *any*
computable function. The known values explode immediately:

```mermaid
flowchart LR
    B1["BB(1) = 1"] --> B2["BB(2) = 6"]
    B2 --> B3["BB(3) = 21"]
    B3 --> B4["BB(4) = 107"]
    B4 --> B5["BB(5) = 47,176,870"]
    B5 --> B6["BB(6) > 10 ^ 10 ^ 10 ^ 18  (astronomical)"]
```

Why is it uncomputable? Because **if you could compute `BB(n)`, you could solve
the Halting Problem.** To decide whether some `n`-state machine halts, run it for
`BB(n)` steps; if it hasn't stopped by then, it never will. A Halting oracle is
hidden inside Busy Beaver — so Busy Beaver must be just as impossible.

The lesson: undecidability is not a rare edge case you can route around. The
moment you ask a non-trivial question about what arbitrary code *does*, you are
standing at the same wall Turing found.
