# Active pharmaceutical ingredient (API) manufacturing

The **active pharmaceutical ingredient (API)**, or **drug substance**, is
the molecule that produces the therapeutic effect. Making it - **primary
manufacturing** - is essentially applied synthetic organic chemistry run
under GMP: a sequence of reaction, work-up, and isolation steps that build
the molecule and then purify it to a defined quality.

A synthesis **route** is a series of steps from cheap starting materials
to the API. Each step typically has:

- **Reaction** - combine reagents in a solvent under controlled
  temperature, often in a jacketed **batch reactor**.
- **Work-up** - quench, extract, wash to remove reagents and by-products.
- **Isolation** - usually **crystallization** (next lesson) to get a pure
  solid, then filtration and drying.

The stakes are **impurity control**. Regulators (ICH Q3A for the drug
substance, and especially ICH M7 for **mutagenic impurities**) require
that impurities be identified and controlled to tiny limits. A late step
that generates a genotoxic impurity can sink a route.

```mermaid
graph LR
    SM["Starting material"] --> RXN["Reaction step"]
    RXN --> WORK["Work-up and extraction"]
    WORK --> CRYST["Crystallization"]
    CRYST --> ISO["Filter and dry"]
    ISO --> NEXT["Next step or final API"]
```

Two engineering ideas dominate route design:

- **Convergent over linear** - build two fragments in parallel and join
  them late, rather than one long chain. A linear route loses yield
  multiplicatively; a convergent one protects your most valuable
  intermediates.
- **Process safety** - many reactions are highly exothermic. Reaction
  calorimetry and **runaway** analysis are mandatory before scale-up.

Yield compounds step by step. For a linear route, overall yield is the
product of the step yields:

```text
Overall yield = y1 x y2 x y3 x ... x yn

Example: a 5-step linear route, each step 85 percent yield
  Overall = 0.85^5 = 0.4437 -> about 44 percent

Same 5 steps but convergent (two 2-step arms + 1 coupling), each 85 percent:
  Longest path is 3 steps -> 0.85^3 = 0.614 -> about 61 percent
  More of the expensive late-stage material survives.
```

Remember: an API route is judged not just on whether it works, but on
yield, purity, safety, cost, and whether every impurity can be controlled
to a proven limit.
