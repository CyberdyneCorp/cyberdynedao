
# Genes, alleles and the language of heredity

A **gene** is a unit of heredity: a stretch of DNA encoding a product (a protein
or functional RNA) at a fixed location, its **locus**. Most genes come in
alternative versions called **alleles** that differ in sequence. A diploid
organism carries two alleles per autosomal locus, one from each parent.

The two alleles together form the **genotype**; the observable trait they
produce is the **phenotype**. If the two alleles are identical the individual is
**homozygous**; if different, **heterozygous**. A **dominant** allele (written in
upper case, $A$) masks a **recessive** one ($a$) in the heterozygote $Aa$.

```mermaid
flowchart LR
  GENE["Gene (locus)"] --> ALL["Alleles: A, a"]
  ALL --> GEN["Genotype: AA, Aa, aa"]
  GEN --> PHE["Phenotype: dominant / recessive"]
```

Genotype does not map to phenotype perfectly. **Penetrance** is the fraction of
individuals with a genotype who show the expected phenotype; **expressivity** is
how strongly it shows. Penetrance often rises with allele dose or age, a
saturating relationship:

```plot
{"title": "Penetrance vs genetic/age load", "xLabel": "risk load (relative)", "yLabel": "fraction affected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "penetrance", "color": "#2563eb"}]}
```

**Next:** how Mendel deduced these rules from peas.
