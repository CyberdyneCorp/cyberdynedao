# Flowcharts & pseudocode

Before writing code, it helps to sketch the algorithm. Two notations dominate:

**Pseudocode** — structured plain language, no strict syntax:

```
READ salary, kWh
value_kWh = salary / 700
total = value_kWh * kWh
WRITE total
```

**Flowcharts** — a visual map of the steps. The standard symbols:

- **Terminator** (rounded / stadium) — *Start* and *End*.
- **Input/Output** (parallelogram) — read or display data.
- **Process** (rectangle) — a calculation or assignment.
- **Decision** (diamond) — a yes/no question that branches the flow.
- **Arrows** — the order in which steps run.

```mermaid
flowchart TB
  S(["Start / End: terminator"]) --> IO[/"Input / Output: read or show data"/]
  IO --> PR["Process: a calculation"]
  PR --> D{"Decision: x > 0?"}
  D -- yes --> Y["one path"]
  D -- no --> N["another path"]
```

A flowchart and the matching pseudocode describe the *same* algorithm; the
diagram makes the **control flow** (especially branches and loops) obvious at a
glance, while pseudocode is faster to jot down. Use whichever helps you *see*
the steps — the goal is to get the logic right on paper, where mistakes are
cheap to fix, before committing it to code.
