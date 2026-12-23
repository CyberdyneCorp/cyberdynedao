
# Sanger sequencing

**Sanger (chain-termination) sequencing**, developed by Frederick Sanger in
1977, dominated for three decades and still anchors many validation workflows.
A single-stranded template is copied by **DNA polymerase** from a primer in the
presence of normal **dNTPs** plus a small fraction of fluorescently labelled
**dideoxynucleotides (ddNTPs)**. A ddNTP lacks the 3'-OH needed to add the next
base, so incorporation **terminates the chain**.

The result is a population of fragments of every possible length, each ending in
a labelled base. **Capillary electrophoresis** separates them by size to
single-base resolution; the colour at each position reads off the sequence as a
**chromatogram**. Read lengths reach ~**500-1000 bp** with very high per-base
accuracy.

```mermaid
flowchart LR
  TEMPLATE["ssDNA template + primer"] --> POL["Polymerase + dNTPs + ddNTPs"]
  POL --> FRAG["Length-terminated fragments"]
  FRAG --> CE["Capillary electrophoresis"]
  CE --> READ["Chromatogram -> sequence"]
```

Sanger is accurate but **low-throughput and costly per base**, which is why the
field moved to massively parallel methods. Its accuracy still makes it the gold
standard for confirming individual variants. Per-base quality is reported as a
**Phred score** $Q = -10 \log_{10}(P_{error})$:

```plot
{"title": "Phred quality maps error probability to a score", "xLabel": "Phred Q score", "yLabel": "error probability", "xRange": [0, 50], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "P(error)", "color": "#2563eb"}]}
```

**Next:** how next-generation sequencing reads millions of fragments at once.
