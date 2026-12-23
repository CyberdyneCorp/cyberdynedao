
# RNA velocity

Pseudotime gives an *ordering* but not a *direction* — which end is the start?
**RNA velocity** adds the arrow of time by exploiting **unspliced (intronic)**
versus **spliced (mature)** mRNA. Newly transcribed pre-mRNA contains introns;
splicing removes them; mature mRNA is then degraded. Counting reads in introns
vs exons estimates both species per gene per cell.

The original model (La Manno et al.) is a simple kinetic system:

$$\frac{du}{dt} = \alpha - \beta u, \qquad \frac{ds}{dt} = \beta u - \gamma s$$

where $u$ is unspliced, $s$ spliced, $\alpha$ transcription, $\beta$ splicing and
$\gamma$ degradation. If a gene has **more unspliced than its steady-state ratio**
predicts, it is being **up-regulated** (future state higher); less unspliced
means it is shutting down. **scVelo** generalized this to a dynamical model.

```mermaid
flowchart LR
  DNA["Transcription (alpha)"] --> U["Unspliced u"]
  U -->|splicing beta| S["Spliced s"]
  S -->|degradation gamma| DEG["Degraded"]
  U --> VEL["Velocity = du,ds -> arrows"]
```

At steady state $s = (\beta/\gamma)\,u$, a straight line. Points **above** the
line have excess spliced (down-regulating); points **below** have excess
unspliced (up-regulating). The steady-state line:

```plot
{"title": "Velocity phase portrait: spliced vs unspliced at steady state", "xLabel": "unspliced (u)", "yLabel": "spliced (s)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.8*x", "label": "steady-state ratio", "color": "#2563eb"}]}
```

**Next:** removing batch effects across datasets.
