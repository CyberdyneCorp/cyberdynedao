# S-parameters & two-port RF networks

At RF we cannot easily measure open- or short-circuit voltages (those mismatches
reflect and even oscillate), so we characterise a network with **scattering
parameters** — ratios of *incident* and *reflected* travelling waves, all in a
matched $50\,\Omega$ environment.

For a two-port (input = port 1, output = port 2):

$$\begin{bmatrix} b_1 \\ b_2 \end{bmatrix} =
\begin{bmatrix} S_{11} & S_{12} \\ S_{21} & S_{22} \end{bmatrix}
\begin{bmatrix} a_1 \\ a_2 \end{bmatrix}.$$

The four parameters have direct meaning:

- $S_{11}$ — **input reflection** (input match / return loss).
- $S_{21}$ — **forward gain** (the one you usually quote in dB).
- $S_{12}$ — **reverse isolation / feedback** (leakage backward; want it small).
- $S_{22}$ — **output reflection** (output match).

The signal-flow picture below shows the waves bouncing through a two-port.

```mermaid
flowchart LR
  A1["incident a₁"] -->|"S₂₁ (gain)"| B2["b₂ → load"]
  A1 -->|"S₁₁ (input reflect)"| B1["b₁ ← back to source"]
  A2["a₂ (from load)"] -->|"S₁₂ (reverse leak)"| B1
  A2 -->|"S₂₂ (output reflect)"| B2
```

The plot sketches a typical amplifier's $|S_{21}|$ (gain) and $|S_{11}|$ (match)
versus frequency: peak gain and best match coincide near the design band.

```plot
{"title": "Amplifier S-parameters vs frequency (qualitative)", "xLabel": "frequency (GHz)", "yLabel": "magnitude (dB)", "xRange": [0.5, 5], "yRange": [-30, 20], "functions": [{"expr": "15 - 6*(x-2.4)^2", "label": "|S₂₁| gain", "color": "#2563eb"}, {"expr": "-5 - 18*exp(-(x-2.4)^2)", "label": "|S₁₁| input match", "color": "#dc2626"}], "points": [{"x": 2.4, "y": 15, "label": "design band 2.4 GHz", "color": "#16a34a", "size": 6}]}
```

A network analyser measures the full S-matrix; it is the universal data sheet of
RF blocks.

**Next:** the wires themselves become circuits — transmission lines.
