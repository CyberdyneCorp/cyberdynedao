# The Halting Problem

Here is the most famous impossible problem in computer science.

> **The Halting Problem:** write a program `halts(program, input)` that returns
> `true` if `program` eventually stops on that `input`, and `false` if it runs
> forever. It must work for **every** program and always answer in finite time.

It sounds plausible. Some cases are trivial. This obviously never stops:

```python
while True:
    pass
```

But this one?

```python
def f(n):
    if collatz_conjecture_holds(n):
        return True
    while True:
        pass
```

Whether `f` halts depends on an unsolved math problem. A truly universal
`halts` would have to settle questions like that for *all* programs at once.

Turing proved **no such program can exist** — by self-reference. Suppose `halts`
existed. Then we could build a troublemaker:

```python
def trouble():
    if halts(trouble, no_input):   # ask: do I halt?
        while True:                # if "yes", loop forever
            pass
    else:
        return                     # if "no", halt immediately
```

`trouble` is deliberately built to **do the opposite** of whatever `halts`
predicts about it. Now ask: does `trouble` halt?

```mermaid
sequenceDiagram
    participant H as halts(trouble)
    participant T as trouble()
    H->>T: predicts "it halts"
    T-->>H: then it loops forever (contradiction!)
    H->>T: predicts "it loops forever"
    T-->>H: then it halts immediately (contradiction!)
    Note over H,T: No consistent answer exists -> halts() cannot exist
```

Either prediction is immediately wrong. The only way out is that our assumption
was false: **`halts` cannot exist.** The Halting Problem is undecidable.

This is the same diagonalization trick Cantor used to show some infinities are
bigger than others, and that Goedel used for incompleteness. The pattern: build
something that *refers to itself* and *negates the answer*, and any
all-knowing decider collapses into paradox.

Why it's not just a curiosity:

- The Halting Problem **reduces to** countless practical questions. "Does this
  program ever crash / leak this secret / reach this line?" all contain a hidden
  halting question, so they inherit its undecidability.
- It confirms Turing's answer to Hilbert: because deciding math statements would
  let you solve halting, deciding math is impossible too.

One domino down. Next we'll see the same wall from the side of pure mathematics.
