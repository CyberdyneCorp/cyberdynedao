
# The SAR concept and activity cliffs

A **structure-activity relationship (SAR)** is the qualitative observation that
changing a molecule's structure changes its activity in a systematic way: adding
a methyl boosts potency, swapping a chlorine for fluorine reduces it, and so on.
SAR is the conceptual parent of QSAR — QSAR makes the relationship *quantitative*.

The whole enterprise rests on the **similar property principle**: structurally
similar molecules tend to have similar activities. Plot activity against a
similarity axis and most pairs cluster along a smooth trend.

But the principle has dramatic exceptions called **activity cliffs**: pairs of
very similar molecules with very *different* activities. A single small change —
a hydrogen for a chlorine at one position — can swing potency 100-fold. Cliffs
are where SAR is most informative (they pinpoint critical interactions) and where
QSAR models fail hardest, because the smoothness assumption breaks.

```plot
{"title": "Smooth SAR trend with an activity cliff region", "xLabel": "structural similarity to lead", "yLabel": "pIC50", "xRange": [0, 10], "yRange": [4, 9], "grid": true, "functions": [{"expr": "4+0.4*x", "label": "smooth SAR", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  CHG["Small structural change"] --> SMOOTH["Smooth SAR: similar activity"]
  CHG --> CLIFF["Activity cliff: large activity jump"]
  CLIFF --> KEY["Reveals a key interaction"]
```

**Next:** matched molecular pairs, a systematic way to read SAR.
