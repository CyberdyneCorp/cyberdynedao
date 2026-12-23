
# Proteomes, metabolomes & the central dogma

The genome is essentially static, but the molecules that actually do the work in
a cell change with time, tissue and condition. The **proteome** is the full set
of proteins expressed by a cell or organism; the **metabolome** is the full set
of small-molecule metabolites (sugars, lipids, amino acids, nucleotides). Unlike
the genome, both are dynamic and context-dependent — one gene can yield many
**proteoforms** through alternative splicing and post-translational modification.

```mermaid
flowchart LR
  A["Genome (DNA)"] --> B["Transcriptome (mRNA)"]
  B --> C["Proteome (proteins)"]
  C --> D["Metabolome (metabolites)"]
  D -.->|feedback| C
```

Why measure them directly? mRNA abundance correlates only weakly with protein
abundance (often $r \approx 0.4$), because translation rate, protein half-life
and modification all intervene. The metabolome sits closest to phenotype — it is
the downstream readout of enzyme activity. **Mass spectrometry (MS)** is the
workhorse for both fields because it can identify and quantify thousands of
molecules in a single run, by measuring mass with extraordinary precision.

The proteome is large: a human cell expresses on the order of $10^4$ protein
species spanning seven orders of magnitude in abundance — the core measurement
challenge this track addresses.

**Next:** how a mass spectrometer turns molecules into a spectrum.
