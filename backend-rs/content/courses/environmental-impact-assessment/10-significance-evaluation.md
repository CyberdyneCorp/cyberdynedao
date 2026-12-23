# Significance evaluation

Identifying impacts is not enough - a study can list dozens. **Significance
evaluation** ranks them, so decision-makers and mitigation effort focus on
what genuinely matters. This is where EIA turns a list into a judgment.

Significance is usually a function of two things:

- **Magnitude** - how large the change is (intensity, extent, duration).
- **Sensitivity / importance** of the receptor - how much the affected
  component matters (a protected species and a common weed differ).

A widely used approach is a **weighted scoring matrix**. Each impact is
scored on several criteria; a weighted sum gives a comparable index:

```text
Significance = w1*Magnitude + w2*Extent + w3*Duration + w4*Reversibility
              (each criterion scored 1 = low, 3 = medium, 5 = high)

Weights:  w1=0.35  w2=0.20  w3=0.20  w4=0.25   (sum = 1.0)
```

A worked calculation for two impacts of a dam:

```python
weights = {"magnitude": 0.35, "extent": 0.20, "duration": 0.20, "reversibility": 0.25}

def significance(scores):
    return round(sum(weights[k] * scores[k] for k in weights), 2)

fish_loss   = {"magnitude": 5, "extent": 3, "duration": 5, "reversibility": 5}
dust_constr = {"magnitude": 3, "extent": 1, "duration": 1, "reversibility": 1}

print(significance(fish_loss))    # 4.65  -> HIGH significance
print(significance(dust_constr))  # 1.70  -> LOW significance
```

Interpreting the index against thresholds (for example: < 2.0 low, 2.0 to
3.5 moderate, > 3.5 high) turns numbers into priorities. The permanent,
irreversible loss of migratory fish scores **high** and demands strong
mitigation; temporary construction dust scores **low** and needs only
routine control.

Two cautions keep scoring honest:

- **Transparency** - state every criterion, weight and threshold. The
  numbers are an aid to judgment, not a substitute for it.
- **Uncertainty** - where prediction is uncertain, say so and apply the
  **precautionary principle**: treat plausible severe impacts seriously
  rather than assuming the best case.

```mermaid
graph TD
    IMP["Identified impact"] --> MAG["Score magnitude"]
    IMP --> EXT["Score extent"]
    IMP --> DUR["Score duration"]
    IMP --> REV["Score reversibility"]
    MAG --> WSUM["Weighted sum"]
    EXT --> WSUM
    DUR --> WSUM
    REV --> WSUM
    WSUM --> RANK["Significance rank low medium high"]
```

Remember: significance turns a long impact list into a priority order -
magnitude times receptor importance, scored transparently, with the
precautionary principle where uncertainty is high.
