
# pH, pKa and buffers

Water self-ionises slightly: $2\,\mathrm{H_2O} \rightleftharpoons \mathrm{H_3O^+}
+ \mathrm{OH^-}$, with $K_w = [\mathrm{H^+}][\mathrm{OH^-}] = 10^{-14}$ at 25 °C.
We measure acidity on the logarithmic **pH** scale, $\mathrm{pH} = -\log_{10}
[\mathrm{H^+}]$, so pure water is pH 7 and blood is tightly held near pH 7.4.

A weak acid HA dissociates with constant $K_a$, and its $\mathrm{p}K_a =
-\log_{10} K_a$ is the pH at which it is half-dissociated. The
**Henderson–Hasselbalch** equation links pH to the ratio of conjugate base to
acid:

$$\mathrm{pH} = \mathrm{p}K_a + \log_{10}\frac{[\mathrm{A^-}]}{[\mathrm{HA}]}.$$

A **buffer** resists pH change because both HA and A⁻ are present to neutralise
added acid or base. Buffering is strongest within ±1 pH unit of the pKa, where a
titration curve is flattest. The sigmoidal titration curve below shows the
fraction deprotonated rising through the pKa (here at pH 5):

```plot
{"title": "Titration curve: fraction deprotonated vs pH", "xLabel": "pH", "yLabel": "fraction as A^-", "xRange": [1, 9], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "A^- / total (pKa = 5)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  HA["Weak acid HA"] -->|"loses H+"| A["Conjugate base A-"]
  A -->|"gains H+"| HA
  ADD["Add strong acid/base"] --> BUF["Buffer pair absorbs change → small ΔpH"]
```

Physiological buffers — bicarbonate, phosphate and proteins — keep cellular pH
in the narrow window enzymes require.

**Next:** carbohydrates, the cell's quick energy and recognition molecules.
