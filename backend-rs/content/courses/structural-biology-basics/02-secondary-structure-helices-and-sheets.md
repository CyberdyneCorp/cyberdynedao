
# Secondary structure: helices and sheets

Local, repeating folds of the backbone — stabilised entirely by **backbone
hydrogen bonds** between the carbonyl oxygen (C=O) and amide hydrogen (N–H) — are
**secondary structure**. The two dominant motifs are the $\alpha$-helix and the
$\beta$-sheet, both proposed by Pauling and Corey in 1951.

In the right-handed **$\alpha$-helix** each C=O hydrogen-bonds to the N–H four
residues ahead ($i \rightarrow i+4$), giving 3.6 residues per turn and a rise of
1.5 Å per residue. Side chains point outward. In a **$\beta$-sheet**, extended
strands lie side by side and hydrogen-bond across the gap; strands can run
**parallel** or **antiparallel** (the latter forms straighter, stronger bonds).
**Turns** and loops connect these elements.

```mermaid
flowchart TB
  BB["Backbone C=O ... H-N hydrogen bonds"] --> H["Alpha-helix: i to i+4, 3.6 res/turn"]
  BB --> S["Beta-sheet: strands H-bond side by side"]
  S --> AP["Antiparallel (stronger)"]
  S --> P["Parallel"]
  H --> SS["Combine into supersecondary motifs"]
  S --> SS
```

Helical content peaks at a characteristic backbone geometry. Plotting a stylised
helix-propensity score against the $\phi$ angle shows a single favoured region
near $-60^\circ$:

```plot
{"title": "Alpha-helix propensity vs phi angle", "xLabel": "phi angle (deg, shifted)", "yLabel": "relative propensity", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-((x-5)^2)/2)", "label": "favoured near phi ~ -60 deg", "color": "#dc2626"}]}
```

**Next:** mapping allowed conformations with the Ramachandran plot.
