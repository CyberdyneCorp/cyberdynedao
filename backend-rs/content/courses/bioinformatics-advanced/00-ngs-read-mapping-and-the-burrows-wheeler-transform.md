
# NGS read mapping and the Burrows-Wheeler transform

**Next-generation sequencing (NGS)** produces hundreds of millions of short
reads. **Read mapping** aligns each read to a reference genome — but full
DP per read against 3 billion bases is hopeless. Modern mappers (**BWA**,
**Bowtie2**) use the **Burrows-Wheeler transform (BWT)** and the **FM-index** to
search in time roughly proportional to read length, independent of genome size.

The BWT reversibly permutes the reference so that exact substring search
becomes a fast backward-extension over a compact index. Inexact matching
(allowing mismatches/indels) is layered on top with seed-and-extend.

```mermaid
flowchart LR
  REF["Reference genome"] --> BWT["BWT + FM-index"]
  READS["Short reads"] --> ALIGN["Backward search + extension"]
  BWT --> ALIGN
  ALIGN --> BAM["Sorted BAM"]
```

**Coverage** (mean reads per base) governs sensitivity. Under a Poisson model,
the probability a base is missed falls exponentially with mean coverage
$\lambda$ as $e^{-\lambda}$, so 30x coverage leaves a negligible fraction
uncovered.

```plot
{"title": "Fraction of genome uncovered vs mean coverage", "xLabel": "mean coverage (x)", "yLabel": "fraction uncovered", "xRange": [0, 15], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "e^(-lambda)", "color": "#dc2626"}]}
```

**Next:** turning aligned reads into confident variant calls.
