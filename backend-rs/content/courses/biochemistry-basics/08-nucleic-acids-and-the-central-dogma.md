
# Nucleic acids and the central dogma

**Nucleotides** are the monomers of nucleic acids: a five-carbon sugar (ribose
in RNA, deoxyribose in DNA), a phosphate, and a nitrogenous base — the purines
**adenine (A)** and **guanine (G)** and the pyrimidines **cytosine (C)**,
**thymine (T)** in DNA, and **uracil (U)** in RNA. Phosphodiester bonds link them
into a directional 5′→3′ backbone.

**DNA** is a right-handed double helix held by complementary base pairing: A–T
(two hydrogen bonds) and G–C (three). The two strands are **antiparallel**, so
one strand's sequence dictates the other's — the chemical basis of faithful
replication.

The **central dogma** describes information flow: DNA is **transcribed** into
messenger RNA, which is **translated** by ribosomes into protein. The genetic
code reads mRNA in non-overlapping triplet **codons**, with 64 codons specifying
20 amino acids plus stop signals (it is redundant, or degenerate).

```mermaid
flowchart LR
  DNA["DNA (genome)"] -->|"replication"| DNA
  DNA -->|"transcription"| RNA["messenger RNA"]
  RNA -->|"translation"| PROT["Protein"]
  PROT --> FUNC["Enzymes & structure"]
```

Because GC pairs have three hydrogen bonds, GC-rich DNA needs a higher
temperature to melt. Melting (denaturation) follows a sharp sigmoidal transition
in absorbance with temperature:

```plot
{"title": "DNA melting curve (fraction of strands separated)", "xLabel": "temperature (°C, shifted)", "yLabel": "fraction denatured", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "denatured fraction", "color": "#dc2626"}]}
```

**Next:** amino acids and how they build proteins.
