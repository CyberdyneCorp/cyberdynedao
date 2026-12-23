# Heat integration and pinch analysis

Many streams in a plant need **heating**; others need **cooling**. Instead
of buying steam for every heater and cooling water for every cooler, you
can make the **hot streams heat the cold streams** through a network of
exchangers. **Heat integration** designs that network; **pinch analysis**
(Linnhoff) is the systematic method to find the best it can do.

The idea: combine all hot streams into one **hot composite curve** and all
cold streams into one **cold composite curve** on a temperature-versus-
enthalpy plot. Slide them together until the closest vertical approach
equals a chosen **minimum temperature difference, delta-T-min** (say 10 C).
That closest point is the **pinch**. It splits the problem in two and sets
the **energy targets**: the minimum hot utility (top) and minimum cold
utility (bottom) the process can possibly need.

Three golden rules follow from the pinch - break them and you waste energy:

```text
1. Do NOT transfer heat across the pinch.
2. Do NOT use hot utility below the pinch (nothing to reject it usefully).
3. Do NOT use cold utility above the pinch.
Above the pinch = heat sink (needs hot utility only).
Below the pinch = heat source (needs cold utility only).
```

A worked mini-target: two hot and two cold streams, delta-T-min = 10 C.

```text
Hot streams give up (need cooling):  H1 200->40 C, H2 150->60 C
Cold streams take up (need heating): C1 30->180 C, C2 50->140 C
Build composite curves, set delta-T-min = 10 C, read the overlap.
Result (illustrative): pinch at 90/80 C hot/cold; targets
  Q_hot,min  = 1.8 MW   (minimum steam)
  Q_cold,min = 1.2 MW   (minimum cooling water)
Any exchanger that moves heat across the 90/80 pinch forces you to add
BOTH more steam and more cooling - pure waste.
```

The payoff: pinch targets tell you the **minimum utilities before you draw
a single exchanger**, so you know how good a network could be and how far
your current design is from ideal. It is a classic energy-and-cost trade:
a smaller delta-T-min saves utilities but needs larger, costlier exchangers.

```mermaid
graph TD
    STREAMS["All hot and cold streams"] --> COMP["Build composite curves"]
    COMP --> DTMIN["Choose delta-T-min"]
    DTMIN --> PINCH["Find the pinch point"]
    PINCH --> TARGET["Set min hot and cold utility targets"]
    TARGET --> NET["Design exchanger network"]
    NET --> RULES["Obey no cross-pinch heat transfer"]
```

Remember: pinch analysis sets the energy targets first - minimum hot and
cold utility - then you design a network that never transfers heat across
the pinch. Targets before design.
