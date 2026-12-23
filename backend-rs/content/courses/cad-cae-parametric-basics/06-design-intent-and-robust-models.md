
# Design intent and robust models

**Design intent** is the set of rules you want the model to obey as it changes:
"these holes stay centred", "the wall is always 2 mm", "the boss tracks the
flange". You encode intent through constraints, smart references, symmetry and
relations — so the *right* things move and the *right* things stay put when a
parameter changes.

A robust model is fully defined, references stable geometry, uses meaningful
feature order, and avoids brittle dependencies. Robustness pays off as the
number of downstream edits grows: brittle models accumulate rebuild errors,
while robust ones absorb change with near-zero rework.

```plot
{"title": "Rework cost vs design-intent quality", "xLabel": "design-intent quality (0-10)", "yLabel": "rework per change (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "rework decay", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  INTENT["Design intent"] --> FD["Fully defined sketches"]
  INTENT --> REF["Stable references - planes, origins"]
  INTENT --> SYM["Symmetry + relations"]
  INTENT --> ORD["Sensible feature order"]
  FD --> ROBUST["Robust, editable model"]
  REF --> ROBUST
  SYM --> ROBUST
  ORD --> ROBUST
```

A quick test: change a key dimension and regenerate. If the model updates as you
expected with no errors, the intent is captured. If geometry collapses or
features fail, the dependencies were fragile.

**Next:** linking dimensions to each other with equations and relations.
