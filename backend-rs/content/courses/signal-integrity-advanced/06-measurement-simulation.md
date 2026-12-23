# Measurement & simulation

Advanced SI is verified with a **toolchain** that spans simulation (before the
board exists) and measurement (after), all speaking the common language of waves,
eyes, and S-parameters.

**Simulation — predict before you build:**

- **2D/3D field solvers** extract the **impedance and S-parameters** of traces,
  vias, and connectors from the physical geometry and material properties — the
  bridge from layout to electrical model.
- **IBIS models** describe a driver/receiver's behaviour (I/V and switching
  characteristics) **without revealing the vendor's transistor netlist** — the
  standard way to simulate chip I/O in SI tools. **IBIS-AMI** adds the SerDes
  **equalization algorithms** so simulators can run millions of bits for
  **statistical link/BER analysis**.
- **SPICE** for detailed transistor/analog behaviour where needed.
- The flow: field solver → channel S-parameters → IBIS/AMI driver+RX → eye/BER
  prediction.

**Measurement — verify the real thing:**

- **TDR (Time-Domain Reflectometry)** — launches a fast step and watches the
  reflections in time to **locate and quantify impedance discontinuities** along a
  trace (a bump at a connector, an impedance dip at a via) — a "radar" for the
  board.
- **VNA (Vector Network Analyzer)** — measures **S-parameters** vs frequency
  (insertion loss S21, return loss S11) — the frequency-domain truth of the
  channel.
- **High-bandwidth real-time / sampling scopes** with SI software capture the
  **eye diagram**, **jitter** decomposition, and **BER bathtub** on the live link.
- **BERT (Bit Error Rate Tester)** drives a known pattern and counts errors
  directly, mapping the **bathtub curve**.

The professional reality: you **simulate to design** (catch problems when fixes are
free — choosing stackup, impedance, termination, equalization) and **measure to
verify** (TDR/VNA/scope/BERT to confirm the hardware matches prediction and to
debug surprises). Mastery of SI is ultimately about **closing the loop** between a
geometry, its electrical model, and the measured eye — so that a multi-gigabit link
hits its BER target with margin, on real, manufacturable, affordable boards.
