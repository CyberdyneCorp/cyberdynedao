
# Nucleic-acid structure and the double helix

DNA and RNA are polymers of **nucleotides**: a sugar (deoxyribose in DNA, ribose
in RNA), a phosphate, and one of four **bases** — adenine, guanine, cytosine and
thymine (uracil in RNA). The sugar–phosphate backbone runs in a definite
$5' \rightarrow 3'$ direction. In 1953 Watson and Crick, using Franklin's X-ray
fibre data, deduced the **double helix**: two antiparallel strands wound around a
common axis.

The strands are held by **complementary base pairing** through hydrogen bonds:
**A pairs with T** (two H-bonds) and **G pairs with C** (three H-bonds). This
complementarity means each strand templates the other — the structural basis of
replication. The canonical right-handed **B-form** helix has ~10.5 base pairs per
turn with a wide **major groove** and narrow **minor groove**, where
sequence-specific proteins read the DNA.

```mermaid
flowchart LR
  NT["Nucleotides: sugar + phosphate + base"] --> BB["5'->3' sugar-phosphate backbone"]
  BB --> BP["Base pairing: A-T (2 H-bonds), G-C (3 H-bonds)"]
  BP --> DH["Antiparallel right-handed double helix"]
  DH --> GR["Major and minor grooves read by proteins"]
```

Because G–C pairs add a third hydrogen bond, duplex stability (its melting
temperature) rises with GC content — more GC, more energy to separate the
strands:

```plot
{"title": "Duplex melting temperature vs GC content", "xLabel": "GC content (%)", "yLabel": "relative melting temperature", "xRange": [0, 100], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+40)", "label": "Tm rises with GC content", "color": "#dc2626"}]}
```

**Next:** the forces that stabilise folded macromolecules.
