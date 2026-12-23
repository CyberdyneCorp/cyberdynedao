# Differential signaling

Almost every fast interface — USB, PCIe, HDMI, Ethernet, SATA, LVDS, DDR strobes —
uses **differential signaling**: the data is carried on a **pair** of traces as the
**difference** between them (one goes high as the other goes low), and the receiver
looks only at **V+ − V−**.

Why this wins at high speed:

- **Noise immunity (common-mode rejection).** Noise and crosstalk couple **almost
  equally** onto both closely-routed traces (**common mode**); subtracting them at
  the receiver **cancels** that common noise, leaving the clean differential
  signal. This is the headline benefit.
- **Tighter return path / lower EMI.** The pair's currents are equal and opposite,
  so their fields largely cancel — radiating less and being less sensitive to a
  perfect reference plane.
- **Lower swing, faster edges.** Because the *difference* is what counts, you can
  use a smaller voltage swing (less power, faster) while keeping margin.

Differential lines have **two impedances**:

- **Differential impedance (Z_diff)** — seen by the difference signal (commonly
  **100 Ω**); set by trace geometry **and** the coupling between the two traces.
- **Common-mode impedance** — seen by signals common to both.

(For tightly-coupled pairs, Z_diff ≈ 2 × the odd-mode impedance of one trace.)

The routing rules that make it work:

- **Match length** within the pair tightly — a length mismatch becomes **skew**,
  converting good differential signal into harmful **common mode** (and closing the
  eye). Designers add tiny serpentine "**bumps**" to length-match.
- **Maintain constant spacing** end-to-end to hold Z_diff constant (keep the
  coupling uniform; route them as a couple).
- **Terminate differentially** (≈100 Ω across the pair at the receiver).
- **Symmetry everywhere** — vias, bends, and connectors should treat both traces
  identically, or you generate **mode conversion** (diff → common), which radiates
  and adds noise.

The big idea: differential signaling buys **robustness against the very effects
this track studies** — crosstalk, supply noise, and reference-plane imperfections —
by rejecting whatever is **common** to the pair. That's why it dominates modern
high-speed I/O, and why **symmetry and length-matching** are the differential
designer's obsessions.
