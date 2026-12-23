
# A first plot with base graphics

A picture exposes structure no summary statistic can. Base R ships capable
plotting functions you can call in one line.

```r
hist(cells$expr)                       # distribution of one variable
boxplot(expr ~ group, data = cells)    # spread by group
plot(cells$dose, cells$response)       # scatter of y vs x
```

Add a trend line with `abline(lm(response ~ dose, data = cells))`, label axes
with `xlab`/`ylab`, and colour points by group with the `col` argument. A scatter
of response against dose frequently follows a sigmoid (logistic) dose–response
curve, which underlies EC50 estimation:

```plot
{"title": "Sigmoid dose-response", "xLabel": "log dose", "yLabel": "response", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "EC50 at log dose 5", "color": "#dc2626"}]}
```

Base graphics are quick for exploration. For polished, layered figures the
**ggplot2** grammar of graphics — the next course — is the standard, but the
habit of *plotting early and often* starts here.

**Next:** test your foundations, then move on to the tidyverse.
