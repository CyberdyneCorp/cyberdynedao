# Directed vs constrained-random testing

How do you generate the stimulus that exercises the DUT? Two philosophies — and the
shift between them defines modern verification.

**Directed testing** — you **hand-write** specific test cases for specific
scenarios: "add 3+4, check 7"; "reset mid-transaction, check recovery".

- **Pros:** precise, readable, great for targeting **known** corner cases and for
  early bring-up.
- **Cons:** **doesn't scale**. You can only write tests for bugs you **think of**,
  and complex designs have astronomically many scenarios. You'll never hand-write
  enough directed tests to cover a real chip — and the bugs that bite are the ones
  **nobody thought to test**.

**Constrained-random testing (CRV)** — you let the tool **generate random**
stimulus, but **constrained** to be **legal** (valid opcodes, in-range addresses,
protocol-correct ordering). The simulator's constraint solver picks random values
satisfying your `constraint` blocks.

- **Pros:** explores a **vast** space automatically and hits **unexpected**
  combinations and corner cases a human would never enumerate — finding the bugs you
  didn't anticipate. Run it for millions of cycles across a regression farm.
- **Cons:** you need **self-checking** (a reference model — you can't predict random
  outputs by hand) and **functional coverage** to know **what** the randomness
  actually hit (next lesson). Pure randomness may also need **steering** toward rare
  scenarios.

The constraints are the craft: too **loose** and you generate illegal stimulus that
falsely fails (or wastes cycles); too **tight** and you re-create directed testing,
missing the surprising cases. Good constraints define the **legal but wide** space.

```
Directed:    you choose the inputs   -> finds bugs you expect
Constrained- the tool chooses, you   -> finds bugs you DON'T expect
random:      bound it to be legal
```

**The modern practice — coverage-driven, mostly random:** start with constrained-
random to blanket the space and surface surprises, **measure coverage** to see
what's been hit, then add **directed tests** (or tighten constraints toward
"interesting" regions) to fill the remaining **coverage holes**. Randomization does
the heavy lifting; directed tests mop up the corners random rarely reaches.

This is the central engine of contemporary verification: **constrained-random
stimulus + self-checking + functional coverage**, iterated until coverage closes.
You'll generate constrained-random stimulus next.
