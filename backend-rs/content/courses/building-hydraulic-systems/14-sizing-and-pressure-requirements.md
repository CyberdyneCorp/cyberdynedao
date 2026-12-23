# Sizing and pressure requirements

Every system above rests on the same two questions: **what pipe diameter**
carries the flow, and **is the pressure enough** at the worst fixture? This
lesson ties the calculations together.

**Estimating peak flow.** Not every fixture runs at once. The **weighted
fixture unit** method assigns each fixture a weight, sums them for the
section, and converts to a probable **peak flow** with an empirical
relation (NBR 5626):

```text
Q = 0.3 x sqrt(sum of weights)   (Q in L/s)
```

**Choosing a diameter.** Pick the pipe so the **velocity** stays in a sane
band - about **0.6 to 3.0 m/s** (too slow silts, too fast erodes and makes
noise/water hammer). From continuity:

```text
Q = A x v = (pi/4) x D^2 x v   ->   D = sqrt( 4 Q / (pi x v) )
```

**Checking pressure.** Available pressure at a fixture is the static head
minus **head loss** (friction + fittings). Friction is estimated with
**Hazen-Williams** or **Darcy-Weisbach**; fittings via equivalent lengths.

```text
Available = static pressure - friction loss - fitting loss
Must remain >= the fixture's minimum flowing pressure (e.g. 10 kPa).
```

```mermaid
graph TD
    W["Sum fixture weights"] --> Q["Peak flow Q"]
    Q --> V["Pick velocity 0.6 to 3.0 m per s"]
    V --> D["Diameter D from continuity"]
    D --> HL["Head loss along pipe"]
    HL --> P["Check residual pressure"]
    P --> OK["Adequate or resize"]
```

**Worked example - diameter for a supply branch.**

```text
Fixtures on a branch, weights: shower 0.4 + basin 0.3 + WC valve 0.3 = 1.0
Peak flow Q = 0.3 x sqrt(1.0) = 0.30 L/s = 0.0003 m3/s

Target velocity v = 1.5 m/s
D = sqrt( 4 x 0.0003 / (pi x 1.5) )
D = sqrt( 0.0012 / 4.712 )
D = sqrt( 0.0002546 ) = 0.0160 m = 16 mm

Choose the next commercial size up: 20 mm (DN20) pipe.
Recheck velocity at 20 mm: v = Q / A = 0.0003 / 0.000314 = 0.95 m/s,
still inside the 0.6 to 3.0 m/s band. Good.
```

Remember: **flow from weights, diameter from a sane velocity, then verify
pressure survives the head loss** - the same loop for supply, drainage,
storm and fire.
