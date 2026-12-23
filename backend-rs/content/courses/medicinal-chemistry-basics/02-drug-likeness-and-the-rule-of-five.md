
# Drug-likeness and the Rule of Five

Most *oral* drugs occupy a narrow region of chemical space. Christopher
Lipinski's **Rule of Five** (1997), derived from marketed drugs, flags poor
absorption/permeability when **two or more** of these limits are broken:

- molecular weight **MW ≤ 500** Da,
- calculated lipophilicity **cLogP ≤ 5**,
- hydrogen-bond **donors ≤ 5** (sum of OH + NH),
- hydrogen-bond **acceptors ≤ 10** (sum of N + O).

Veber's rules add **rotatable bonds ≤ 10** and **polar surface area (PSA) ≤ 140
Å²** for good oral bioavailability. These are *guidelines*, not laws — many
successful drugs (and most biologics) break them — but they keep early design
honest.

Lipophilicity (logP) is a central dial. Too low and the molecule cannot cross
membranes; too high and it is insoluble, promiscuous and metabolically labile.
Permeability rises with logP up to an optimum and then falls, giving the classic
parabolic relationship:

```plot
{"title": "Membrane permeability vs lipophilicity (parabolic)", "xLabel": "logP", "yLabel": "relative permeability", "xRange": [-2, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.15*(x-3)^2)", "label": "optimum near logP 2-3", "color": "#2563eb"}]}
```

```mermaid
flowchart TB
  RO5["Rule of Five"] --> MW["MW <= 500"]
  RO5 --> LP["cLogP <= 5"]
  RO5 --> HBD["H-bond donors <= 5"]
  RO5 --> HBA["H-bond acceptors <= 10"]
  RO5 --> VEB["Veber: rot. bonds <= 10, PSA <= 140"]
```

**Next:** the functional groups that carry a drug's activity.
