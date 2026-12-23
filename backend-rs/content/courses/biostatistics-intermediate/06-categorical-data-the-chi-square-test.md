
# Categorical data & the chi-square test

When both variables are categorical — treatment vs outcome, genotype vs
phenotype — cross-tabulate into a **contingency table** and test for association
with the **chi-square test**:
$$\chi^2 = \sum \frac{(O - E)^2}{E},$$
where $O$ are observed counts and $E = \dfrac{(\text{row total})(\text{col total})}{n}$
are the counts expected under independence. Large $\chi^2$ (small p) means the
variables are associated.

The reference $\chi^2$ density shifts right as degrees of freedom grow:

```plot
{"title": "Chi-square density (df = 4)", "xLabel": "χ²", "yLabel": "density", "xRange": [0, 16], "yRange": [0, 0.2], "grid": true, "functions": [{"expr": "x*exp(-x/2)/4", "label": "df = 4", "color": "#dc2626"}]}
```

Caveats: the approximation needs **expected counts ≥ 5**; for sparse $2\times2$
tables use **Fisher's exact test**. Effect sizes for tables include the **odds
ratio** and **relative risk**, central to epidemiology.

**Next:** modelling relationships with regression.
