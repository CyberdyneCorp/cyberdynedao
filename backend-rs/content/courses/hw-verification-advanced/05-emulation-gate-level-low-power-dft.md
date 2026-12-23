# Emulation, gate-level, low-power & DFT

Beyond RTL simulation, sign-off requires verifying the design through the **rest of
the flow** — at speed, after synthesis, with power intent, and for testability. A
survey of the advanced verification surfaces:

**Emulation & FPGA prototyping — verification at speed.** RTL simulation is
thorough but **slow** (kHz–MHz effective clock), far too slow to **boot an OS** or
run real software workloads on a big SoC. **Hardware emulators** (specialized
boxes) and **FPGA prototypes** map the design onto reconfigurable hardware running
**thousands to millions of times faster**, enabling:

- **Hardware-software co-verification** — run real firmware/drivers/OS on the
  pre-silicon design (find HW/SW integration bugs before tape-out).
- **Long, realistic workloads** — boot sequences, video frames, network traffic —
  infeasible in simulation.
- Trade-off: emulation has **less visibility/debuggability** than simulation and
  costs a lot — used **alongside** simulation, not instead.

**Gate-level simulation (GLS).** After **synthesis** turns RTL into a **gate
netlist**, you simulate that netlist — often with **timing (SDF back-annotation)** —
to catch what RTL sim can't: **X-propagation** issues, **reset/initialization**
problems, **timing-related** bugs, and synthesis/tool mismatches. Slow, so run
selectively; complemented by **STA** (static timing analysis) for timing sign-off
and **LEC** (logical equivalence checking — formally prove the netlist == RTL).

**Low-power verification (UPF/CPF).** Modern chips aggressively **power-gate** and
**voltage-scale** regions. The **power intent** (which domains shut off, isolation,
retention, level-shifters) is captured in **UPF** and must be **verified**: that
isolation cells prevent X-corruption when a domain is off, retention restores
state, and power sequencing is correct. A functional-only sim **misses** these —
power-aware simulation is its own sign-off.

**Design-for-Test (DFT) & manufacturing test.** Separate from *functional*
verification: ensuring the fabricated chip can be **tested for manufacturing
defects**. **Scan chains** stitch flip-flops into shift registers; **ATPG**
(Automatic Test Pattern Generation) creates patterns to detect stuck-at/transition
faults; **fault coverage** measures the fraction of possible defects detectable;
**BIST** (built-in self-test) tests memories/logic on-chip; **JTAG/boundary scan**
tests board-level connectivity. DFT verification confirms the test logic works and
hits its fault-coverage target.

The big-picture sign-off view: a chip is signed off when it's verified
**functionally** (sim + formal + coverage), **at speed** (emulation/HW-SW), **post-
synthesis** (GLS, STA, LEC), **for power** (UPF), and **for manufacturability**
(DFT/ATPG fault coverage) — each a distinct verification discipline. "Verified"
means correct across **all** these axes, which is why pre-silicon sign-off is such a
broad, multi-tool effort.
