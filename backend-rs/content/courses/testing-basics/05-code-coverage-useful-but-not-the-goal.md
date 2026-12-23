# Code coverage

**Coverage** measures how much of your code your tests execute — line coverage,
**branch coverage** (were both sides of each `if` taken?), etc. It's a useful
flashlight: it shows you **untested** code.

But coverage is a **necessary, not sufficient** signal:

- **High coverage ≠ good tests.** You can *execute* a line without *asserting*
  anything about it. 100% coverage with weak assertions catches nothing.
- **It can't see missing cases.** Coverage tells you the code you have is run —
  not that you handled the empty list, the negative number, or the timeout you
  never wrote code for.

So returns diminish, and chasing the last few percent often means testing
trivial getters or impossible branches:

```plot
{"title": "Bugs found vs coverage: diminishing returns", "xLabel": "coverage %", "yLabel": "real bugs caught", "xRange": [0, 100], "yRange": [0, 1.05], "functions": [{"expr": "1 - exp(-0.045*x)", "label": "value", "color": "#16a34a"}]}
```

Pragmatic use: set a **floor** (e.g. 80–90%) as a CI gate to stop coverage
*regressing*, focus the effort on **critical paths and edge cases**, and judge
test quality by whether tests actually *fail when you introduce a bug*
(mutation testing, in the Advanced course, measures exactly that). Coverage is a
means, never the goal.
