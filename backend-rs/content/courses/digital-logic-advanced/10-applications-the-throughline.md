# Applications & the throughline

Everything in this track builds the digital world:

- **Processors** - CPUs, GPUs, and microcontrollers are datapaths (ALUs,
  register files, pipelines) steered by FSMs - exactly what you've built.
- **Accelerators** - AI/ML chips, video codecs, and crypto engines are custom
  datapaths squeezing out performance per watt.
- **Networking** - switches and NICs parse and route packets in hardware at line
  rate, with FIFOs and clock-domain crossings everywhere.
- **DSP** - the filters and FFTs from the Signals track run as pipelined
  multiply-accumulate hardware on FPGAs and ASICs.
- **Everywhere else** - every sensor, motor driver, display, and radio has a
  state machine and a datapath at its core.

## SystemVerilog vs. VHDL in the real world

Both are alive and hiring. **SystemVerilog** dominates US semiconductors and
*verification* (its testbench features are unmatched); **VHDL** is strong in
Europe, defense, and aerospace (its strict typing catches bugs at compile time).
Many teams design in one and verify in the other - and increasingly verify in
**CocoTB/Python** regardless of the design language.

```mermaid
flowchart LR
  SPEC["spec"] --> RTL["RTL (SystemVerilog / VHDL)"]
  RTL --> VER["verify (CocoTB / UVM)"]
  VER --> SYN["synthesize + place & route"]
  SYN --> HW["FPGA / ASIC"]
  VER -. bug found .-> RTL
```

## The throughline

Digital design is a small set of ideas used over and over: **gates** form
**combinational** logic; **flip-flops** add **memory**; a **clock** plus
**setup/hold** discipline makes it reliable; **FSMs** add control and
**datapaths** do the work; and **verification** proves it before it costs
silicon. Describe the *intent* in SystemVerilog or VHDL, check it hard in
CocoTB, and let synthesis turn it into hardware. The tools differ; the
discipline is the same.

**Next:** the final check.
