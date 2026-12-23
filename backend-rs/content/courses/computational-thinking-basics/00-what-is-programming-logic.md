# What is programming logic?

**Programming logic** is the skill of organising a solution as a **sequence of
steps a computer can execute**. Before you think about a language, think about
the *reasoning*: which data goes in, what must be computed, and which result
must come out.

A computer executes instructions **exactly as written**, in order — it has no
common sense. So the order of the steps matters enormously, and "almost right"
is wrong.

The vocabulary you'll use throughout this track:

- **Problem** — something to solve, e.g. *compute a car's average fuel use*.
- **Input** — the data you're given, e.g. *distance* and *litres*.
- **Processing** — the formula or decision, e.g. *distance / litres*.
- **Output** — the final answer shown to the user, e.g. *12 km/l*.

Think of a recipe: ingredients (input), the steps (processing), the finished
dish (output). Programming is writing that recipe precisely enough that a
literal-minded machine can follow it.

```mermaid
flowchart LR
  P["Problem: average fuel use"] --> I["Input: distance, litres"]
  I --> PR["Processing: distance / litres"]
  PR --> O["Output: 12 km/l"]
```

**The golden rule:** if you can't explain the solution in simple steps to a
person, you're not ready to write it as code. Logic first, syntax second — that
order is the whole point of this track.
