
# Toxicology and dose-response thresholds

Paracelsus' dictum — *"the dose makes the poison"* — is the foundation of
**toxicology**. Toxicity may be **on-target** (an exaggerated pharmacological
effect) or **off-target** (action at unintended sites), and may be acute or
chronic. A central regulatory concept is the **threshold**: for most non-genotoxic
effects there is a **NOAEL** (no-observed-adverse-effect level) below which no
harm is detected, from which safe human exposures are derived by applying
uncertainty factors.

Many toxicities are **mechanistic** rather than the parent drug itself. The
classic example is **acetaminophen (paracetamol)**: normal doses are conjugated
safely, but in overdose the minor CYP2E1 pathway floods the liver with the
reactive metabolite **NAPQI**, which depletes glutathione and binds proteins —
treated by replenishing glutathione with **N-acetylcysteine**. Modern safety
work also screens for **hERG** channel block (QT prolongation) and uses
biomarkers and *in vitro* assays to predict organ toxicity early.

```plot
{"title": "Threshold (sigmoidal) toxic dose-response", "xLabel": "log dose", "yLabel": "fraction with toxic effect", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-6)))", "label": "toxic response (threshold near NOAEL)", "color": "#dc2626"}]}
```

**Next:** pharmacogenomics and personalised dosing.
