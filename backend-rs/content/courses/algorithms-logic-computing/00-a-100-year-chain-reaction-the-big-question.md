# A 100-year chain reaction: the big question

Almost everything in modern computing — your phone, the cloud, the AI that
writes code — traces back to a single, surprisingly boring question a
mathematician asked nearly a century ago:

> **Can every mathematical problem be solved by an algorithm?**

In the 1920s, David Hilbert dreamed of *automating mathematics*. He asked
whether there is a universal mechanical procedure that, given any mathematical
statement, decides whether it is true. He called it the
**Entscheidungsproblem** (German for "decision problem"). The hope: turn the
crank, and math answers itself.

In 1936, Alan Turing answered: **no**. But to prove it, he first had to define
what an "algorithm" even *is* — and in doing so he invented the abstract
blueprint of every computer ever built. That single "no" is the bedrock this
whole course stands on.

From there, a chain reaction:

```mermaid
timeline
    title 100 years of computer science, in one breath
    1928 : Hilbert asks the Entscheidungsproblem
    1931 : Goedel - incompleteness theorems
    1936 : Turing - the machine, and the Halting Problem ("no")
    1948 : Shannon - information, the bit, entropy
    1950s : Logic + circuits become real computers
    2012 : Deep learning works (data + compute)
    2017 : Transformers - "attention is all you need"
    2020s : Large language models, AI agents
```

Notice the shape of the story. Turing **defined the machine**; Shannon gave it a
**currency** (the bit); decades of work gave it **data and architectures**; and
modern AI **turned the dial to maximum**. Every layer is astonishing — and yet
the very first result, Turing's "no", drew a hard boundary that *no amount of
scale will ever cross*.

This course is about that boundary. Not to discourage you — most real problems
*can* be attacked by algorithms — but because knowing **where the edges are**
makes you a far sharper engineer. By the end you will understand why "just throw
more compute at it" is sometimes not a strategy but a category error.

Here is the throughline to keep in mind:

> A computer is a machine for running algorithms. An algorithm is a **finite**
> procedure. But mathematics is full of **infinities** — infinitely many
> numbers, programs, and proofs. The drama of this course is what happens when
> we try to squeeze that infinitude into a finite machine.
