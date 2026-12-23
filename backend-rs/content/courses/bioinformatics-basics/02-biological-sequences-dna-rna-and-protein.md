
# Biological sequences: DNA, RNA and protein

The three core biological polymers are read as **strings** in bioinformatics.
**DNA** uses a 4-letter alphabet $\{A, C, G, T\}$; **RNA** replaces $T$ with $U$;
**proteins** use a 20-letter amino-acid alphabet. DNA is double-stranded, with
$A$ pairing $T$ and $C$ pairing $G$ — **complementary base pairing**, which lets
each strand template the other.

The **central dogma** describes information flow: DNA is **transcribed** into
mRNA, which is **translated** into protein. Translation reads mRNA in triplets
(**codons**); the 64 codons map to 20 amino acids plus stop signals via the
**genetic code**, which is redundant (degenerate).

```mermaid
flowchart LR
  DNA["DNA (A C G T)"] -->|transcription| RNA["mRNA (A C G U)"]
  RNA -->|translation| PROT["Protein (20 amino acids)"]
  DNA -->|replication| DNA
```

Because there are 4 DNA letters, a random $k$-mer (substring of length $k$)
has $4^k$ possible values, so the space of motifs grows explosively with length —
the reason specific sequences are informative.

```plot
{"title": "Number of distinct DNA k-mers", "xLabel": "k-mer length k", "yLabel": "4^k distinct k-mers", "xRange": [0, 6], "yRange": [0, 4200], "grid": true, "functions": [{"expr": "4^x", "label": "4^k", "color": "#dc2626"}]}
```

GC content (fraction of $G$+$C$) varies between organisms and genome regions and
is a simple but useful descriptor for classification and quality control.

**Next:** the central computational problems bioinformatics solves.
