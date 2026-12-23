# Can we automate math? The Entscheidungsproblem

Now we can state Hilbert's dream precisely. The **Entscheidungsproblem** asks:

> Is there a single algorithm that takes **any** statement in first-order logic
> and decides — always, in finite time — whether it is provable (true)?

If such an algorithm existed, mathematics would, in a sense, be **solved**: hard
conjectures would become a matter of waiting for the machine to print "true" or
"false". Whole research careers would be replaced by a loop.

To reason about this we need the idea of a **decision problem** — a yes/no
question about an input — and what it means to *decide* one:

```mermaid
flowchart TD
    P["A decision problem<br/>(a yes/no question)"] --> Q{"Is there an algorithm that<br/>ALWAYS halts with the<br/>correct yes/no answer?"}
    Q -->|"yes"| D["DECIDABLE<br/>e.g. 'is n prime?'"]
    Q -->|"no"| U["UNDECIDABLE<br/>e.g. the Entscheidungsproblem"]
```

Many problems are happily **decidable**: "is this number prime?", "does this
finite graph have a cycle?", "is this propositional formula a tautology?". For
these, a guaranteed-terminating procedure exists.

But in 1936 Turing (and independently Alonzo Church) proved the
Entscheidungsproblem is **undecidable**. There is no universal algorithm that
decides the truth of arbitrary mathematical statements. Math **cannot** be fully
automated.

The strategy of Turing's proof is worth savouring, because it is the template
for almost every limit in this course:

1. Define precisely what an algorithm is (the Turing machine — done last lesson).
2. Find one specific problem and show **no** Turing machine can solve it (that's
   the Halting Problem — next lesson).
3. Show that *if* you could decide arbitrary math statements, you could solve
   that impossible problem too. Contradiction — so deciding math is impossible.

This is **reduction**: "if I could solve A, I could solve B; but B is known
impossible; therefore A is impossible." It is the single most important proof
technique in computability. Once one domino (the Halting Problem) falls, it
knocks over a whole row of "can we automate ___?" questions.

So let's go knock over that first domino.
