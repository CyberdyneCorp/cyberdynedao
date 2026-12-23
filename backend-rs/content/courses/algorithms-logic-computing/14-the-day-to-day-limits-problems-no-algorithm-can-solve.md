# The day-to-day limits: problems no algorithm can solve

This is the lesson that pays for the others. These limits are not abstract
trivia — they shape real engineering every day. First, a vital distinction:

```mermaid
flowchart TD
    P["Your problem"] --> Q1{"Does ANY algorithm<br/>always solve it?"}
    Q1 -->|"no"| UC["UNCOMPUTABLE<br/>no universal algorithm exists<br/>(a math limit, not a hardware one)"]
    Q1 -->|"yes"| Q2{"Can it be solved<br/>in reasonable time?"}
    Q2 -->|"often not at scale"| NP["INTRACTABLE<br/>(e.g. NP-hard) - solvable<br/>but maybe not quickly"]
    Q2 -->|"yes"| OK["Tractable - go build it"]
    style UC fill:#ffe0e0
    style NP fill:#fff2cc
```

**Uncomputable** is the strong claim: even with *infinite* CPU and memory, no
single algorithm works for all cases. Here are everyday problems that hit that
wall — almost always via the Halting Problem or Rice's theorem:

| Real-world wish | Why it's impossible in general |
|---|---|
| **Bug-free software, proven automatically** — "prove this arbitrary program never crashes / deadlocks" (avionics, banking, smart contracts) | "Does it ever reach a bad state?" is a halting/semantic question -> undecidable |
| **A perfect antivirus** — detect *all* malware, *zero* false positives | "Does this program ever behave maliciously?" is a non-trivial semantic property -> Rice |
| **Provably safe AI agents** — "will this autonomous agent *never* take a catastrophic action?" | For arbitrarily general agents, this is a semantic property of behaviour -> undecidable |
| **Perfect compression for every file** | Pigeonhole: most files are incompressible; no algorithm shrinks all inputs |
| **"Does this code implement this spec?"** — automatic spec/code equivalence | Program equivalence is undecidable in general |
| **Read a user's true intent** — they ask for X but really need Y | "Understanding" is not a fully formalisable function |
| **Perfectly predict the market** | Reflexivity: the prediction changes the system -> self-reference |

Notice the recurring shapes: **behaviour over all inputs**, **self-reference**,
and **infinitude**. Whenever a wish has those, suspect a wall.

```mermaid
mindmap
  root(("No universal<br/>algorithm"))
    Halting-flavoured
      "will it crash / loop / reach line X?"
      "is this agent always safe?"
    Rice-flavoured
      "perfect malware detection"
      "does code match spec?"
    Information limits
      "compress every file"
    Self-reference
      "predict a market you act in"
```

**But — undecidable does NOT mean "nobody ever solves it".** This is the most
important nuance in the course:

- "Undecidable" means *no single algorithm works for **all** inputs.*
- For **specific** inputs, humans and specialised tools succeed all the time.
  Static analyzers prove many real programs terminate; type checkers catch whole
  classes of bugs; mathematicians prove individual theorems by hand; antivirus
  vendors use heuristics and machine learning that are usefully good, just not
  perfect.

So the engineering posture is not despair — it's **honesty about guarantees**.
You trade a *perfect, universal* answer for a *good-enough, bounded* one: tests
instead of proofs of correctness, sandboxes and least-privilege instead of
proven-safe agents, monitoring and kill-switches instead of certainty.

The deepest takeaway of the whole 100-year story:

> **Not everything that is precisely defined is computable.** Some problems are
> beyond algorithms — not because our machines are too slow, but because of the
> mathematical nature of computation itself. Knowing which problems those are is
> what separates an engineer who promises the impossible from one who designs
> for the possible.
