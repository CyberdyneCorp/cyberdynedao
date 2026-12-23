
# Meiosis: the cellular basis of inheritance

Mendel's "factors" are carried on **chromosomes**, and **meiosis** is the
reduction division that explains his laws physically. Meiosis halves the
chromosome number, taking a diploid (2n) cell to haploid (n) gametes in two
rounds, **meiosis I** and **meiosis II**.

```mermaid
flowchart LR
  CELL["Diploid germ cell (2n)"] --> MI["Meiosis I: homologs separate"]
  MI --> CELL2["Two haploid cells (n, sister chromatids)"]
  CELL2 --> MII["Meiosis II: sister chromatids separate"]
  MII --> GAM["Four haploid gametes (n)"]
```

The key event is **prophase I**, where homologous chromosomes pair (synapsis)
and exchange segments by **crossing over**, then line up. The independent
orientation of each homolog pair at metaphase I is the physical basis of
**independent assortment**, while the separation of homologs is **segregation**.

Two mechanisms generate gamete diversity: **independent assortment** gives $2^n$
combinations ($n$ chromosome pairs), and **crossing over** recombines alleles
along chromosomes. The probability that at least one of several gametes is fully
recombinant rises and saturates with the number sampled:

```plot
{"title": "Chance of a recombinant gamete vs gametes sampled", "xLabel": "gametes sampled (relative)", "yLabel": "P(at least one recombinant)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "cumulative probability", "color": "#2563eb"}]}
```

Errors in this process — **nondisjunction** — cause **aneuploidy** such as
trisomy 21.

**Next:** tying genes to chromosomes and to sex.
