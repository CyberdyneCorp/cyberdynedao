
# Enzyme inhibition

Most drugs work by **inhibiting enzymes**, and the inhibition mechanism is read
directly from how $K_m$ and $V_{max}$ change.

A **competitive** inhibitor binds the active site and competes with substrate. It
raises the apparent $K_m$ (more substrate needed to reach half-$V_{max}$) but
leaves $V_{max}$ unchanged, because saturating substrate outcompetes the
inhibitor. A **noncompetitive** inhibitor binds elsewhere and lowers $V_{max}$
while $K_m$ is unchanged. An **uncompetitive** inhibitor binds only the ES
complex, lowering both $K_m$ and $V_{max}$.

```mermaid
flowchart LR
  C["Competitive"] --> CK["Km ↑, Vmax —"]
  N["Noncompetitive"] --> NK["Km —, Vmax ↓"]
  U["Uncompetitive"] --> UK["Km ↓, Vmax ↓"]
```

The diagnostic signature appears on the velocity curve. A competitive inhibitor
shifts the hyperbola to the right (larger effective $K_m$) — the same $V_{max}$
is reached, but only at higher substrate. Compare uninhibited (left, $K_m=2$)
with competitively inhibited (right, $K_m=6$):

```plot
{"title": "Competitive inhibition raises apparent Km", "xLabel": "substrate [S] (mM)", "yLabel": "initial velocity v0", "xRange": [0, 20], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "no inhibitor (Km=2)", "color": "#2563eb"}, {"expr": "8*x/(6+x)", "label": "competitive (Km=6)", "color": "#dc2626"}]}
```

**Irreversible** inhibitors (e.g. aspirin acetylating cyclooxygenase) form
covalent bonds and permanently disable the enzyme.

**Next:** the energy currency that all this catalysis serves — ATP and redox.
