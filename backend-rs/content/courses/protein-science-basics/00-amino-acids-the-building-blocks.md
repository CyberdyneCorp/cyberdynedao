
# Amino acids: the building blocks

Proteins are linear polymers of **amino acids**. Each of the twenty standard
amino acids shares the same backbone — a central $\alpha$-carbon bonded to an
amino group ($-\mathrm{NH_3^+}$), a carboxyl group ($-\mathrm{COO^-}$), a
hydrogen, and a variable **side chain** (R group) — and differs only in that R
group. The side chain decides everything: charge, polarity, size and chemistry.

We classify side chains as **nonpolar/hydrophobic** (Ala, Val, Leu, Ile, Phe),
**polar uncharged** (Ser, Thr, Asn, Gln), **acidic** (Asp, Glu) and **basic**
(Lys, Arg, His). Special cases matter: glycine (R = H) is tiny and flexible,
proline kinks the backbone, and cysteine can form **disulfide bonds**.

```mermaid
flowchart LR
  AA["Amino acid: NH3+ - CHR - COO-"] --> NP["Nonpolar: Ala Val Leu"]
  AA --> PU["Polar uncharged: Ser Asn"]
  AA --> AC["Acidic: Asp Glu"]
  AA --> BA["Basic: Lys Arg His"]
```

Because amino acids carry both acidic and basic groups, their net charge depends
on pH. The fraction of a group in its deprotonated form follows a sigmoid set by
its $\mathrm{p}K_a$ (here the carboxyl, pKa about 2):

```plot
{"title": "Carboxyl deprotonation vs pH", "xLabel": "pH", "yLabel": "fraction as COO-", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-2)))", "label": "COO- fraction (pKa 2)", "color": "#dc2626"}]}
```

**Next:** how amino acids link into chains through the peptide bond.
