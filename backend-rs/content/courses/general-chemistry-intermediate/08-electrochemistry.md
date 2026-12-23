
# Electrochemistry

Electrochemistry harnesses **redox** reactions to drive or extract electrical
work. A **galvanic (voltaic) cell** spontaneously converts chemical energy to
electricity; an **electrolytic cell** uses electricity to force a nonspontaneous
reaction.

```mermaid
flowchart LR
  ANODE["anode (oxidation, -)"] -->|electrons via wire| CATHODE["cathode (reduction, +)"]
  ANODE -->|ions via salt bridge| CATHODE
```

Each half-reaction has a **standard reduction potential** $E°$ (vs the standard
hydrogen electrode). The overall cell potential is:

$$E°_{cell} = E°_{cathode} - E°_{anode}$$

A positive $E°_{cell}$ means spontaneous, tied to free energy by
$\Delta G° = -nFE°_{cell}$ with Faraday's constant $F = 96485\ \text{C/mol}$.

Away from standard conditions the **Nernst equation** corrects for
concentrations:

$$E = E° - \frac{RT}{nF}\ln Q$$

so cell voltage falls logarithmically as products accumulate (as $Q$ rises):

```plot
{"title": "Nernst: cell potential falls as ln Q rises", "xLabel": "reaction quotient Q", "yLabel": "cell potential E (V)", "xRange": [0.1, 10], "yRange": [0.5, 1.5], "grid": true, "functions": [{"expr": "1.1-0.0257*log(x)", "label": "E vs Q (n=1)", "color": "#dc2626"}]}
```

This underlies batteries, fuel cells, corrosion and electroplating.

**Next:** when ionic solids dissolve — solubility equilibria.
