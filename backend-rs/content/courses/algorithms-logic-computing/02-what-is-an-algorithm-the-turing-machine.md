# What is an algorithm? The Turing machine

Before we can ask "what can't algorithms do?", we need a precise definition of
**algorithm**. Intuitively, an algorithm is a *finite list of unambiguous steps*
that, given an input, eventually produces an output — like a recipe a machine
can follow with no creativity required.

Turing made this precise with an imaginary device now called the **Turing
machine**. It is deliberately minimal:

- an **infinite tape** divided into cells (the memory),
- a **read/write head** that sits over one cell,
- a small **table of rules** (the program),
- and a **current state**.

At each step the machine reads the symbol under the head, and the rule for
*(state, symbol)* tells it what to write, which way to move (left/right), and
which state to enter next.

```mermaid
flowchart LR
    subgraph Tape
      direction LR
      C1["...|1|0|1|1|0|..."]
    end
    H["Read/Write head<br/>(current state)"] --> C1
    R["Rule table:<br/>(state, symbol) -><br/>(write, move, next state)"] --> H
```

A tiny rule table behaves like a state machine. For example, a machine that
flips bits until it hits a blank:

```mermaid
stateDiagram-v2
    [*] --> Scan
    Scan --> Scan: read 0 / write 1, move right
    Scan --> Scan: read 1 / write 0, move right
    Scan --> Halt: read blank
    Halt --> [*]
```

That's it. No screen, no internet — yet this is enough to compute **anything any
computer can compute**. That claim is the **Church-Turing thesis**: every
"effective procedure" (anything a human could in principle carry out
mechanically with paper and pencil) can be done by a Turing machine. Different
formalisms — Turing machines, lambda calculus, your favourite programming
language — all turn out to capture exactly the same set of computable functions.
We call such languages **Turing-complete**.

Two consequences matter for the rest of the course:

1. **"Computable" has a precise meaning.** A function is computable if *some*
   Turing machine computes it. This lets us prove that certain functions are
   **not** computable — a mathematical fact, not a temporary limitation.
2. **Programs are data.** A Turing machine's rule table can itself be written on
   a tape and fed to another machine — a **universal** machine that runs any
   program. This is why your laptop can run any app; it is also the seed of the
   self-reference trick that breaks the Halting Problem two lessons from now.

Keep the core image: an algorithm is a **finite** rulebook. The power — and the
limits — of computing both flow from that finiteness.
