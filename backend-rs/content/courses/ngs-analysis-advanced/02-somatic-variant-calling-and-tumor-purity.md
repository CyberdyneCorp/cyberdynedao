
# Somatic variant calling and tumor purity

**Somatic** mutations arise in tissue (notably tumors) and are absent from the
germline, so they are called by **subtracting** a matched **normal**.
**Mutect2 (GATK)**, **Strelka2** and **VarScan2** contrast tumor and normal
pileups to find variants present only in the tumor, then filter sequencing
artifacts with **panels of normals** and read-orientation models (e.g. FFPE
oxidation).

The central difficulty is the **variant allele fraction (VAF)**. A germline het
sits near 0.5, but a somatic VAF reflects **tumor purity** $\rho$, **copy
number**, and **clonality**: a heterozygous mutation in a diploid clonal region
shows $\text{VAF}=\rho/2$. **Subclonal** mutations and low-purity samples push
VAF toward the noise floor, so somatic calling demands **higher depth** (often
$\ge200\times$, or thousands of $\times$ for liquid-biopsy ctDNA with UMIs to
suppress error). VAF distributions also reveal **clonal architecture** and
mutational **signatures** (e.g. SBS context spectra).

```mermaid
flowchart LR
  T["Tumor BAM"] --> M["Mutect2 / Strelka2"]
  N["Matched normal BAM"] --> M
  PON["Panel of normals"] --> M
  M --> FILT["Filter artifacts"]
  FILT --> SOM["Somatic VCF + VAF"]
```

Detectable VAF scales with tumor purity for a clonal diploid het mutation;
sensitivity falls as purity drops:

```plot
{"title": "Somatic VAF vs tumor purity (clonal diploid het)", "xLabel": "tumor purity (x10 = 0..1)", "yLabel": "expected VAF", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/20", "label": "VAF = purity/2", "color": "#dc2626"}]}
```

**Next:** deep-learning callers and pangenome references.
