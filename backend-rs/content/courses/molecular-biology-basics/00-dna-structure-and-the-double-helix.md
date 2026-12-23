
# DNA structure and the double helix

**Deoxyribonucleic acid (DNA)** stores genetic information as a polymer of four
**nucleotides**: adenine (A), thymine (T), guanine (G) and cytosine (C). Each
nucleotide is a **deoxyribose sugar**, a **phosphate** group and a **nitrogenous
base**. Sugars and phosphates link through **phosphodiester bonds** to form a
backbone with directionality: a free 5'-phosphate at one end and a 3'-hydroxyl at
the other.

In 1953 **Watson and Crick**, using **Rosalind Franklin's** X-ray diffraction,
described the **double helix**: two antiparallel strands wound around a common
axis. The bases face inward and pair by hydrogen bonds following **Chargaff's
rules** — A pairs with T (two H-bonds), G pairs with C (three H-bonds).

```mermaid
flowchart LR
  STRAND1["5' -> 3' strand"] -->|A=T, G≡C base pairs| STRAND2["3' <- 5' strand"]
  SUGAR["Deoxyribose + phosphate backbone"] --> STRAND1
  SUGAR --> STRAND2
```

Because G-C pairs share three hydrogen bonds and A-T only two, GC-rich DNA is
more thermally stable. The fraction of strands that stay paired falls
sigmoidally as temperature rises through the **melting temperature** $T_m$:

```plot
{"title": "DNA melting (denaturation) curve", "xLabel": "temperature (relative)", "yLabel": "fraction double-stranded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-1/(1+exp(-(x-5)))", "label": "fraction paired", "color": "#2563eb"}]}
```

**Next:** how RNA differs and what it does.
