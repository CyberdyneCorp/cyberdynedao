
# Feedback, robustness and homeostasis

Feedback closes a network on itself. **Negative feedback** — an output that
suppresses its own production — drives **homeostasis** and stability; the
classic example is bacterial **chemotaxis**, which achieves *exact adaptation*:
the cell returns to its baseline tumbling rate regardless of the absolute
attractant level, sensing only changes. **Positive feedback** — an output that
boosts its own production — creates amplification and **bistability** (memory,
all-or-none decisions like cell-cycle commitment).

**Robustness** is a system-level property: the phenotype is insensitive to
parameter or environmental variation. It arises from network structure
(redundancy, feedback, modularity), not from any single molecule, and is a
recurring theme of systems biology.

```mermaid
flowchart LR
  STIM["Stimulus"] --> OUT["Output"]
  OUT -->|negative feedback| OUT
  OUT --> RESP["Adapted response"]
```

After a step stimulus, an adaptive (negative-feedback) circuit spikes then
relaxes back toward baseline — the signature of homeostatic control:

```plot
{"title": "Adaptation: response relaxes back to baseline", "xLabel": "time after step", "yLabel": "output", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "adapting response", "color": "#16a34a"}]}
```

**Next:** check your understanding of the fundamentals.
