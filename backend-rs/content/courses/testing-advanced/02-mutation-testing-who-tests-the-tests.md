# Mutation testing

Coverage tells you code *ran*; it can't tell you your assertions are any good. A
test that executes a line but checks nothing gives false confidence.
**Mutation testing** measures test quality directly by asking: *if I introduce a
bug, will a test catch it?*

How it works:

1. The tool makes small **mutants** of your code — flip `>` to `>=`, `+` to `-`,
   `and` to `or`, `True` to `False`, delete a line.
2. It runs your test suite against each mutant.
3. If a test **fails**, the mutant is **killed** (good — your tests caught the
   injected bug). If all tests still **pass**, the mutant **survived** (bad —
   that change is invisible to your tests).

Your **mutation score** = killed / total mutants. Surviving mutants point at
exactly where your tests are weak — a line you execute but never truly check.

It's the honest answer to "are these tests actually protecting me?" — far more
meaningful than a coverage percentage. Tools: `mutmut`/`cosmic-ray` (Python),
Stryker (JS), PIT (Java). The catch is **cost**: running the whole suite once
per mutant is slow, so target it at critical modules and run it periodically (not
every commit). Use it to find and fix the gaps coverage can't see.
