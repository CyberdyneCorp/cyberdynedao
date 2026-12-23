
# Chemistry of biomolecules

Life runs on organic chemistry. The four classes:

- **Amino acids & proteins:** 20 α-amino acids, each chiral (L) and amphoteric
  (the **zwitterion** at physiological pH). Their side-chain pKa values set the
  net charge; the **isoelectric point** pI is where net charge is zero. Peptide
  (amide) bonds link them; folding is driven by H-bonds and the hydrophobic
  effect.
- **Carbohydrates:** polyhydroxy aldehydes/ketones that cyclize to hemiacetals,
  creating the **anomeric** center (α/β); glycosidic bonds build di- and
  polysaccharides (starch, cellulose).
- **Nucleic acids:** nucleotides (base + sugar + phosphate) whose
  complementary base pairing (A–T, G–C) encodes information.
- **Lipids:** fatty acids and membrane phospholipids.

Enzymes are protein catalysts. Most obey **Michaelis–Menten** kinetics: the
initial rate rises with substrate then saturates as active sites fill, defined by
$V_{max}$ and the Michaelis constant $K_m$ (the [S] giving half $V_{max}$):

$$v = \frac{V_{max}\,[S]}{K_m + [S]}.$$

```plot
{"title": "Michaelis-Menten enzyme kinetics", "xLabel": "[S] (substrate)", "yLabel": "initial rate v", "xRange": [0, 20], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  BIO["Biomolecules"] --> AA["Amino acids → proteins (zwitterion, pI)"]
  BIO --> CB["Carbohydrates (anomeric C, glycosidic bond)"]
  BIO --> NA["Nucleic acids (base pairing A-T, G-C)"]
  BIO --> LP["Lipids (membranes)"]
```

**Next:** how we determine structure and design molecules computationally.
