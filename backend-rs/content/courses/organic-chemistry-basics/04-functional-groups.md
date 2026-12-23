
# Functional groups

A **functional group** is a specific atom or arrangement that dominates a
molecule's reactivity. Recognizing them lets you predict behaviour without
memorizing every compound. The major families, roughly by oxidation level of
carbon:

- **Hydrocarbons:** alkanes (C–C), alkenes (C=C), alkynes (C≡C), arenes (benzene
  ring).
- **Single-bond heteroatoms:** alcohols (–OH), ethers (C–O–C), amines (C–N),
  halides (C–X).
- **Carbonyl (C=O) family:** aldehydes (–CHO), ketones (C=O), and the
  *carboxylic acid derivatives* — carboxylic acids (–COOH), esters (–COOR),
  amides (–CONR₂), acyl halides, anhydrides, plus nitriles (C≡N).

Within the acyl family, reactivity toward nucleophilic acyl substitution falls
as the leaving group gets worse: acyl halide > anhydride > ester ≈ acid > amide.
A clean indicator is the carbonyl C=O stretch in the infrared spectrum, which
shifts with the attached group:

```plot
{"title": "Carbonyl C=O IR stretch by group", "xLabel": "group index (amide→acyl halide)", "yLabel": "wavenumber (cm^-1)", "xRange": [1, 5], "yRange": [1620, 1830], "grid": true, "functions": [{"expr": "1640 + 38*x", "label": "C=O stretch", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  FG["Functional groups"] --> HC["Hydrocarbons: alkane/ene/yne/arene"]
  FG --> SB["Single bond: -OH, -O-, -N, -X"]
  FG --> CO["Carbonyl: aldehyde/ketone/acid/ester/amide/nitrile"]
```

**Next:** naming compounds systematically with IUPAC rules.
