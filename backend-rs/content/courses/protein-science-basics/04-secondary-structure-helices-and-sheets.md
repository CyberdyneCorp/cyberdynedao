
# Secondary structure: helices and sheets

Local, repetitive backbone folding stabilised by hydrogen bonds is
**secondary structure**. The two dominant motifs are the **alpha-helix** and the
**beta-sheet**, both predicted by Pauling and Corey from the geometry of the
planar peptide unit.

In the **alpha-helix** the backbone coils so that each carbonyl oxygen
hydrogen-bonds to the amide N–H four residues ahead ($i \to i+4$). It rises
about 1.5 Å per residue with 3.6 residues per turn, and side chains point
outward. In a **beta-sheet**, extended strands lie side by side, hydrogen-bonded
across strands; arrangements can be **parallel** or **antiparallel**, the latter
forming more linear, stronger hydrogen bonds.

```mermaid
flowchart LR
  BB["Backbone H-bonding"] --> H["Alpha-helix: i to i+4 H-bonds"]
  BB --> S["Beta-sheet: inter-strand H-bonds"]
  S --> AP["Antiparallel"]
  S --> PA["Parallel"]
  BB --> T["Turns and loops connect elements"]
```

Different residues have different helix propensities. Alanine and leucine favour
helices; glycine and proline disrupt them. The cumulative stabilisation of a
helix grows then saturates with length as end effects become negligible:

```plot
{"title": "Helix stabilisation vs length", "xLabel": "helix length (residues)", "yLabel": "relative stability", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+4)", "label": "stability", "color": "#16a34a"}]}
```

**Next:** how secondary elements pack into a tertiary fold.
