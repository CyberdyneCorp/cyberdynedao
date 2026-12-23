
# Drug-likeness and Lipinski's rules

A potent binder is useless if it cannot reach its target. **Drug-likeness**
captures whether a molecule's physicochemical properties are compatible with
oral absorption. Christopher **Lipinski's "Rule of Five" (Ro5)** flags poor
absorption when a molecule violates two or more of: molecular weight
$\le 500\,\mathrm{Da}$; calculated lipophilicity $\log P \le 5$; hydrogen-bond
**donors** $\le 5$; hydrogen-bond **acceptors** $\le 10$.

Later refinements add **rotatable bonds** $\le 10$ and **polar surface area
(PSA)** $\le 140\,\text{Å}^2$ (Veber's rules) for good bioavailability. These
are heuristics, not laws — many natural products and antibiotics break them —
but they bias libraries toward developable chemical space.

```mermaid
flowchart TB
  M["Molecule"] --> MW["MW <= 500 Da"]
  M --> LP["logP <= 5"]
  M --> HD["H-bond donors <= 5"]
  M --> HA["H-bond acceptors <= 10"]
  MW --> RO5{"<= 1 violation?"}
  LP --> RO5
  HD --> RO5
  HA --> RO5
  RO5 -->|yes| OK["Likely orally absorbable"]
```

Lipophilicity drives membrane permeation but too much causes poor solubility
and toxicity — permeability rises with $\log P$ then plateaus:

```plot
{"title": "Membrane permeability vs lipophilicity", "xLabel": "logP", "yLabel": "relative permeability", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating permeability", "color": "#2563eb"}]}
```

**Next:** the ADMET properties that govern a drug's fate in the body.
