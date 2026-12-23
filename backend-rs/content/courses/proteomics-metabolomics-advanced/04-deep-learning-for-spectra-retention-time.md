
# Deep learning for spectra & retention time

Classical search engines treat fragment intensities as roughly equal. In reality
fragmentation is reproducible and predictable — which **deep learning** now
exploits. Models like **Prosit**, **DeepMass** and **pDeep** predict, from a
peptide sequence and charge, the full MS2 **fragment intensity pattern** and the
**retention time**, with accuracy rivaling experiment.

```mermaid
flowchart LR
  A["Peptide sequence + charge"] --> B["Deep model (LSTM/Transformer)"]
  B --> C["Predicted MS2 intensities"]
  B --> D["Predicted retention time"]
  C --> E["Rescore PSMs / build in-silico library"]
  D --> E
```

This enables three advances. First, **predicted spectral libraries** make
library-free DIA practical (DIA-NN), removing the need for costly experimental
libraries. Second, **rescoring** tools (e.g. via Percolator with predicted
features, MS2Rescore) compare observed and predicted intensity vectors, using the
**spectral angle** as a powerful feature that pushes more true PSMs above 1% FDR.
Third, retention-time prediction filters chemically impossible identifications.

The spectral angle $SA = 1 - \frac{2}{\pi}\arccos(\cos\theta)$ between observed
and predicted intensity vectors rises sharply for correct matches:

```plot
{"title": "Spectral angle gain in rescoring", "xLabel": "match quality (a.u.)", "yLabel": "true PSMs recovered (rel.)", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "recovery with ML features", "color": "#2563eb"}]}
```

De novo sequencing models (Casanovo, a transformer) now read spectra directly
into sequence, useful when no database exists.

**Next:** measuring proteomes one cell at a time.
