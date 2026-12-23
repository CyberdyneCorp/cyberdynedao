# Material balances on a single unit (no reaction)

With no reaction, a steady-state unit obeys **Input = Output** for total
mass **and for every species independently**. That gives you a set of
simultaneous equations you solve for the unknowns.

The method, every time:

1. **Draw and label** the flowchart - every stream with its flow and
   composition, unknowns as symbols.
2. **Choose a basis** - a convenient amount (100 kg of feed, 100 kmol/h)
   to anchor the arithmetic.
3. **Count** - unknowns versus independent balance equations. A unit
   with `S` species gives `S` independent balances (total mass is the sum
   of the species balances, so it is not extra).
4. **Solve** the equations.

Worked example - a **separator** splits a feed into two product streams:

```text
Feed F: 1000 kg/h, 50 percent benzene (B) / 50 percent toluene (T)
Top D:  overhead, 95 percent B / 5 percent T
Bottom W: bottoms,10 percent B / 90 percent T
Find D and W.

Total mass:  F = D + W          ->  1000 = D + W
Benzene:     0.50 F = 0.95 D + 0.10 W
             500 = 0.95 D + 0.10 W
Substitute W = 1000 - D:
  500 = 0.95 D + 0.10 (1000 - D)
  500 = 0.95 D + 100 - 0.10 D
  400 = 0.85 D    ->  D = 470.6 kg/h
  W = 1000 - 470.6 = 529.4 kg/h
Check toluene: 0.05(470.6) + 0.90(529.4) = 23.5 + 476.5 = 500 = 0.50 F  OK
```

The independent check (toluene) closing to the feed confirms the answer.

```mermaid
graph LR
    F["Feed 1000 kg per h"] --> SEP["Separator"]
    SEP --> D["Top 95 percent benzene"]
    SEP --> W["Bottom 90 percent toluene"]
```

Remember: label, pick a basis, write one balance per species, and verify
with the balance you did not use to solve.
