
# Bioinorganic chemistry: metals in biology

Roughly a third of all proteins use **metal ions** for structure, electron
transfer or catalysis. **Bioinorganic chemistry** explains how nature tunes metal
centres with protein-supplied ligands.

```mermaid
flowchart LR
  M["metal cofactor"] --> O2["O2 transport: Fe in hemoglobin/myoglobin"]
  M --> ET["electron transfer: Fe-S clusters, cytochromes (Cu, Fe)"]
  M --> CAT["catalysis: Zn in carbonic anhydrase, Mo in nitrogenase"]
  M --> STR["structure: Zn fingers, Ca signalling"]
```

**Iron** in the **heme** of hemoglobin reversibly binds O$_2$; cooperative
binding across four subunits gives the famous **sigmoidal** oxygen-binding curve,
modelled by the **Hill equation** $\theta = p^n / (K + p^n)$ with $n > 1$:

```plot
{"title": "Cooperative O2 binding (Hill, n>1)", "xLabel": "oxygen partial pressure (arb.)", "yLabel": "fraction saturated", "xRange": [0.1, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill (n=2)", "color": "#dc2626"}]}
```

Other highlights: **zinc** as a Lewis-acid catalyst in carbonic anhydrase;
**molybdenum/iron** in **nitrogenase** fixing N$_2$ to ammonia under ambient
conditions; **manganese** in photosystem II splitting water; **copper** and
**iron** clusters shuttling electrons in respiration. Metal toxicity and
chelation therapy (EDTA, deferoxamine) are the clinical flip side.

**Next:** the methods used to see and predict all of this.
