# Numerical methods & smart antennas

Modern antenna engineering rests on two advanced pillars: **simulating**
electromagnetics numerically (you rarely have closed forms for real antennas), and
**adapting** antennas intelligently in real time.

**Computational electromagnetics (CEM)** — solving Maxwell's equations numerically
to predict an antenna's behaviour before building it. The major methods, each suited
to different problems:

- **Method of Moments (MoM)** — solves integral equations on the **conductor
  surfaces/wires**; extremely efficient for **wire antennas and metallic
  structures** (the engine behind **NEC**, the classic wire-antenna tool). Scales
  poorly for large dielectric volumes.
- **FEM (Finite Element Method)** — divides the volume into a mesh; great for
  **complex 3D geometries and dielectrics** (e.g. **HFSS**). Frequency-domain,
  handles intricate structures.
- **FDTD (Finite-Difference Time-Domain)** — steps Maxwell's equations on a grid in
  **time**; naturally **broadband** (one run gives a wide frequency response) and
  great for **transient/wideband** and large problems (e.g. **CST**, used widely for
  EMC too).

The workflow: model the geometry → mesh → solve → extract pattern, gain, impedance,
S-parameters → iterate the design. CEM is to antennas what SPICE is to circuits —
and like all simulation, it must be **validated against measurement** (previous
lesson). Trade-offs: MoM for wires/metal, FEM for complex 3D/dielectric, FDTD for
broadband/transient/large — and all face the **electrically-large** problem (huge
meshes at high frequency) that drives ongoing research (and GPU acceleration).

**Smart / adaptive antennas** — arrays that **sense and respond** to the
environment in real time (building on phased arrays + MIMO):

- **Adaptive beamforming** — continuously adjust element weights to **maximize SNR**
  toward the desired user **and steer nulls onto interferers** (algorithms: **MVDR/
  Capon**, LMS; **direction-of-arrival** estimation via **MUSIC/ESPRIT**). The basis
  of interference-resistant comms and radar.
- **Beam tracking** — follow moving users/beams (essential for mmWave's pencil
  beams).
- **Reconfigurable antennas** — electronically change pattern, frequency, or
  polarization (via switches/varactors/MEMS) to adapt to conditions.

**The frontier — Reconfigurable Intelligent Surfaces (RIS):** passive (or nearly
passive) surfaces of many tiny reconfigurable elements that **reflect/shape**
incident waves to **redirect** signals around blockages — turning the *environment
itself* into a controllable part of the link ("smart radio environments"), a hot
6G research direction.

**The throughline of the entire track:** antennas progressed from a **fixed wire**
that radiates a fixed pattern, to **arrays** that synthesize beams, to **phased/
MIMO** arrays steered and multiplexed electronically, to **massive MIMO/mmWave**
serving many users with pencil beams, toward **smart, adaptive, and reconfigurable**
systems — even shaping the environment with RIS. Throughout, the same fundamentals
rule: **radiation, patterns, gain, interference, and propagation**. Master those,
and from a dipole to a 256-element 5G array to a 6G RIS, it's all the same physics —
applied with ever more control over **where the energy goes**.
