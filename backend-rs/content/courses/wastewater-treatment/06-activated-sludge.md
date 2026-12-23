# Activated sludge

**Activated sludge** is the most widely used secondary (biological)
process. It is a **suspended-growth** system: a dense mixed culture of
bacteria (the **biomass** or **MLSS - mixed liquor suspended solids**)
floats in an **aeration tank**, eating the dissolved organic matter while
air is blown in to supply oxygen. The mixture then flows to a **secondary
clarifier** where the biomass settles; most is **recycled** back to keep
the population high, and the surplus is wasted as **secondary sludge**.

Two control parameters define an activated-sludge design:

- **F/M ratio (food to microorganism)** - the BOD load divided by the
  mass of biomass. It sets how hard the bugs work.
- **Sludge age (theta_c, solids retention time)** - the average time
  biomass stays in the system. Longer sludge age gives more complete,
  more stable treatment and enables nitrification.

```text
Design example - aeration tank volume from sludge age

Given:
  Q = 3,200 m3/day            (flow)
  S0 = 300 mg/L BOD           (after primary removal)
  Se = 20 mg/L BOD            (target effluent)
  X  = 3,000 mg/L MLSS        (biomass in tank)
  Y  = 0.6 kg VSS per kg BOD  (yield)
  kd = 0.06 per day           (decay)
  theta_c = 10 days           (sludge age)

Volume (complete-mix, simplified):
  V = [theta_c x Q x Y x (S0 - Se)] / [X x (1 + kd x theta_c)]
    = [10 x 3,200 x 0.6 x (300 - 20) x 1e-3] / [3,000 x (1 + 0.06 x 10) x 1e-3]
    = [10 x 3,200 x 0.6 x 280 x 1e-3] / [3,000 x 1.6 x 1e-3]
    = 5,376 / 4.8 = 1,120 m3

Hydraulic retention time:
  HRT = V / Q = 1,120 / 3,200 = 0.35 day = about 8.4 hours
```

```mermaid
graph LR
    IN["Settled sewage"] --> AER["Aeration tank with biomass"]
    AIR["Blown air supplies oxygen"] --> AER
    AER --> CLAR["Secondary clarifier"]
    CLAR --> OUT["Clarified effluent"]
    CLAR --> RAS["Return sludge keeps biomass high"]
    RAS --> AER
    CLAR --> WAS["Waste surplus sludge"]
```

Remember: activated sludge keeps a hungry biomass in suspension, feeds it
oxygen and sewage, then settles and recycles it. F/M and sludge age are
the two knobs that tune everything.
