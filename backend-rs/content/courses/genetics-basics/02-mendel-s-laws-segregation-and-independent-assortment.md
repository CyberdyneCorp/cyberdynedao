
# Mendel's laws: segregation and independent assortment

Gregor Mendel crossed true-breeding pea lines and counted offspring ratios,
inferring discrete "factors" (genes) decades before DNA was known. Two laws
emerged.

The **law of segregation**: the two alleles of a gene separate during gamete
formation, so each gamete carries exactly one. A heterozygote $Aa$ produces $A$
and $a$ gametes in equal proportion.

The **law of independent assortment**: alleles of *different* genes segregate
independently (for genes on different chromosomes), so a dihybrid $AaBb$ makes
$AB$, $Ab$, $aB$, $ab$ gametes in equal 1:1:1:1 ratio.

```mermaid
flowchart TB
  P["Parent Aa"] --> G1["Gamete A (1/2)"]
  P --> G2["Gamete a (1/2)"]
  D["Dihybrid AaBb"] --> AB["AB"]
  D --> Ab["Ab"]
  D --> aB["aB"]
  D --> ab["ab"]
```

These rules are probabilistic. For $n$ independently assorting heterozygous loci,
the number of distinct gamete genotypes is $2^n$, which grows explosively — the
engine of genetic variety:

```plot
{"title": "Distinct gamete genotypes vs heterozygous loci", "xLabel": "number of loci n", "yLabel": "gamete types (2^n)", "xRange": [0, 8], "yRange": [0, 260], "grid": true, "functions": [{"expr": "2^x", "label": "2^n", "color": "#dc2626"}]}
```

**Next:** working the monohybrid and dihybrid crosses.
