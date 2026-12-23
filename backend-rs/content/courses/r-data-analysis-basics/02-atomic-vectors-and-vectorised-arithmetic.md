
# Atomic vectors and vectorised arithmetic

Everything in R is built from **vectors**. An atomic vector holds elements of
one type: `logical`, `integer`, `double`, or `character`. Even a single number is
a length-1 vector. Build one with `c()` (combine):

```r
conc <- c(0, 1, 2, 5, 10)      # double
log2(conc + 1)                 # applied to every element at once
```

Arithmetic is **element-wise**. When lengths differ R **recycles** the shorter
vector, which is powerful but a classic source of silent bugs if lengths are not
multiples. Indexing is **1-based** and very flexible: positive indices keep,
negative indices drop, and a logical vector filters.

```r
conc[conc > 2]          # logical subsetting -> 5, 10
conc[-1]                # drop the first element
```

A response that saturates with dose is a recurring shape in biology — the
Michaelis–Menten curve $v=\frac{V_{max}[S]}{K_m+[S]}$ is the canonical example:

```plot
{"title": "Saturating response v vs substrate [S]", "xLabel": "[S]", "yLabel": "v", "xRange": [0,20], "yRange": [0,9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "Vmax=8, Km=2", "color": "#2563eb"}]}
```

Missing values are the special `NA`; most functions take `na.rm = TRUE` to skip
them.

**Next:** lists, factors and the data frame.
