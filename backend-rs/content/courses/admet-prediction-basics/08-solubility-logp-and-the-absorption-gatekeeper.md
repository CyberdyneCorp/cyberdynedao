# Solubility, logP and the absorption gatekeeper

For an oral drug to be absorbed it must first **dissolve**. A molecule that
never enters solution cannot cross the gut wall, no matter how potent. Aqueous
solubility is therefore the gatekeeper of absorption.

**logP**, the octanol-water partition coefficient, measures lipophilicity. As
logP rises, solubility usually *falls* but membrane permeability *rises* — the
classic ADMET trade-off. A useful sweet spot for oral drugs is roughly
**logP 1–3**.

```plot
{"title": "Fraction absorbed vs lipophilicity (schematic)", "xLabel": "logP", "yLabel": "Relative absorption", "xRange": [0,8], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "permeability-limited rise", "color": "#16a34a"}]}
```

At very high logP, poor solubility drags absorption back down, giving a
bell-shaped real-world relationship. The **Developability Classification System
(DCS)** and the **Biopharmaceutics Classification System (BCS)** group drugs by
solubility and permeability into four classes — Class II (low solubility, high
permeability) being the most common formulation headache.

Tools like RDKit estimate logP (Crippen's **clogP**) and solubility (**ESOL**,
log S) directly from structure, enabling early ranking before any synthesis.

**Next:** test your ADMET basics.
