# hERG and cardiotoxicity prediction

The **hERG** potassium channel (encoded by *KCNH2*) carries the cardiac
repolarizing current I_Kr. Drugs that block hERG prolong the **QT interval**,
risking the lethal arrhythmia **torsades de pointes**. hERG liability has caused
high-profile withdrawals (terfenadine, cisapride), so it is a mandatory safety
endpoint (ICH S7B / the newer CiPA initiative).

The channel's large, aromatic-lined inner cavity binds many basic, lipophilic
drugs — a broad pharmacophore that makes hERG block frustratingly common. Risk
is usually expressed as an **IC50** (potency of block), and the **safety margin**
is the ratio of hERG IC50 to the free therapeutic plasma concentration; margins
below ~30-fold raise concern.

```plot
{"title": "hERG block: fraction inhibited vs concentration", "xLabel": "log[drug] (relative)", "yLabel": "Fraction blocked", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "sigmoid concentration-response", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  D[Drug] --> H[hERG block]
  H --> Q[QT prolongation]
  Q --> T[Torsades risk]
```

Classifiers (random forests, GNNs trained on hERG bioactivity data) predict
block from structure; medicinal chemists then mitigate it by reducing basicity
(lowering pKa) or lipophilicity, or by disrupting the cation-π / hydrophobic
interactions that drive binding.

**Next:** hepatotoxicity and structural alerts.
