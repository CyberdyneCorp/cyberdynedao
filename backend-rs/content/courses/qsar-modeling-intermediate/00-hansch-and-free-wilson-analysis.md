
# Hansch and Free-Wilson analysis

The two classical linear QSAR frameworks take opposite philosophies.

The **Hansch (linear free-energy) approach** uses *continuous physicochemical*
descriptors. Its signature equation captures a parabolic dependence on
lipophilicity, because activity rises with membrane penetration then falls when
the compound is too lipophilic to leave the lipid phase:
$$pIC_{50} = a(\log P) - b(\log P)^2 + \rho\sigma + c.$$
The optimum $\log P^{*} = a/2b$ is where activity peaks.

```plot
{"title": "Hansch parabola in logP", "xLabel": "logP", "yLabel": "pIC50", "xRange": [-1, 7], "yRange": [4, 9], "grid": true, "functions": [{"expr": "8.5 - 0.3*(x-3)^2", "label": "pIC50", "color": "#2563eb"}]}
```

The **Free-Wilson (de novo) approach** instead treats activity as an additive
sum of *substituent contributions*: each substituent at each position adds a
fixed increment $a_{ij}$ to the activity of a base scaffold,
$pIC_{50} = \mu + \sum a_{ij}$. It needs no external descriptors but cannot
predict substituents it has never seen. The two views are complementary, and the
**mixed Hansch-Free-Wilson** model combines them.

```mermaid
flowchart TB
  CLS["Classical linear QSAR"] --> H["Hansch: physicochemical (logP, sigma, Es)"]
  CLS --> FW["Free-Wilson: additive substituent constants"]
  H --> MIX["Mixed Hansch-Free-Wilson"]
  FW --> MIX
```

**Next:** what to do when descriptors are correlated and outnumber compounds.
