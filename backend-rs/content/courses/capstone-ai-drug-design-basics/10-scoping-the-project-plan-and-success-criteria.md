# Scoping the project plan and success criteria

A capstone needs a plan you can be held to. State the **objective** as a target
product profile in miniature: e.g. "identify 5 commercially available
compounds with predicted $pIC_{50} > 7$, drug-like properties, and confirmed
binding in a docking model." Vague goals make success unfalsifiable.

Then lay out the **stages and gates**. Each gate is a go/no-go decision with an
explicit threshold, so weak candidates are killed cheaply and early — the
economic logic of the whole field.

```mermaid
flowchart LR
  Plan[Objective + criteria] --> Data[Data assembled]
  Data --> Model[Model trained + validated]
  Model --> Screen[Virtual screen]
  Screen --> Gate{Hits meet criteria?}
  Gate -->|yes| Dossier[Decision dossier]
  Gate -->|no| Iterate[Refine + loop]
```

Crucially, decide your validation strategy *now*: a scaffold split, a held-out
test set, and a baseline to beat. Resources are finite, so the plan also says
how many compounds you can afford to "test" (dock, simulate, or buy) — the
budget that the whole loop is optimized against.

```plot
{"title": "Value of catching failures earlier in the plan", "xLabel": "stage of failure", "yLabel": "cost incurred", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "cost", "color": "#dc2626"}]}
```

**Next:** check your knowledge.
