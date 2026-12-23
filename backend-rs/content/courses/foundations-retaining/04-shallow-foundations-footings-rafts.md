# Shallow foundations (footings, rafts)

A **shallow foundation** spreads a structural load onto competent soil
near the surface, at an embedment depth roughly comparable to its width.
When the ground close to the surface is strong enough, shallow foundations
are the cheapest and simplest choice.

The common types:

- **Isolated (spread) footing** - a single pad under one column. The most
  common element; sized so the soil pressure stays within allowable.
- **Strip footing** - a continuous footing under a wall or a line of
  columns.
- **Combined footing** - one footing under two or more columns, used when
  they are close or near a property line.
- **Raft (mat) foundation** - a single thick slab under the whole
  structure. Chosen when column loads are heavy, soil is weak, or footings
  would otherwise overlap. It averages pressure and bridges soft spots.

Sizing an isolated footing is fundamentally area from pressure: pick a
plan area so the applied pressure does not exceed the allowable bearing
pressure `q_all`.

```text
Isolated footing sizing - service load method:

    Required area  A_req = P / q_all
    Square footing side  B = sqrt(A_req)

Worked example - column load P = 1200 kN, q_all = 250 kPa:

    A_req = 1200 kN / 250 kPa = 4.8 m^2
    B = sqrt(4.8) = 2.19 m   ->  adopt B = 2.20 m (A = 4.84 m^2)

Check contact pressure:
    q = P / A = 1200 / 4.84 = 248 kPa  <=  250 kPa   OK
```

A **raft** is preferred once the summed footing area would exceed roughly
half the building footprint, or where differential settlement between
separate footings would be intolerable - the stiff slab ties the columns
together and shares load.

```mermaid
graph TD
    LOAD["Column and wall loads"] --> Q["Which soil is competent"]
    Q -->|"strong shallow soil"| SHALLOW["Shallow foundation"]
    SHALLOW --> FOOT["Isolated or strip footing"]
    SHALLOW --> COMB["Combined footing"]
    SHALLOW --> RAFT["Raft when loads heavy or soil weak"]
    Q -->|"weak shallow soil"| DEEP["Go to deep foundation"]
```

Remember: shallow foundations turn a concentrated column load into a soil
pressure. Size for area first (q_all), then verify bearing capacity and
settlement - the next two lessons.
