
# The folding landscape and kinetics

How does a chain find its fold so fast? Levinthal's paradox notes that random
search over astronomically many conformations would take longer than the age of
the universe, yet small proteins fold in milliseconds. The resolution is the
**funnel-shaped energy landscape**: instead of one path, the chain rolls
downhill along many routes toward the native basin, biased at every step toward
native-like contacts. The funnel's width is conformational entropy; its depth is
energy.

Folding rate is set by the height of the highest barrier — the **transition
state**. Its position is probed by $\phi$-value analysis (mutating residues and
seeing whether they are native-like at the barrier). Some proteins populate
metastable **intermediates** or get trapped in misfolded states, the origin of
aggregation diseases. **Chaperones** (GroEL/GroES, Hsp70) provide protected
environments that prevent off-pathway aggregation.

```mermaid
flowchart TB
  U["Unfolded ensemble (wide, high)"] --> TS["Transition state (barrier)"]
  TS --> I["Optional intermediate"]
  I --> N["Native basin (narrow, low)"]
  TS --> N
  U -. aggregation .-> AGG["Misfolded / aggregated"]
  CH["Chaperones"] --> N
```

Under simple two-state kinetics, folding is first order, so the unfolded
population decays exponentially toward the native state with rate $k_f$:

```plot
{"title": "Approach to native state (first-order kinetics)", "xLabel": "time (relative)", "yLabel": "fraction still unfolded", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "exp(-k_f t)", "color": "#dc2626"}]}
```

**Next:** determining structures by X-ray crystallography.
