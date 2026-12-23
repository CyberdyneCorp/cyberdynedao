# FPGA vs. ASIC & the synthesis flow

Your RTL is just a description until a toolchain turns it into hardware. Two
destinations:

| | FPGA | ASIC |
|--|------|------|
| What it is | reconfigurable chip (LUTs, FFs, DSPs, block RAM) | custom-fabricated silicon |
| Cost | cheap per chip, instant | huge up-front (masks), cheap at volume |
| Speed/power | good | best |
| Turnaround | minutes to reprogram | months per fab spin |
| Use when | prototyping, low/medium volume | high volume, peak performance |

## The flow (RTL to hardware)

```mermaid
flowchart LR
  RTL["RTL: SystemVerilog / VHDL"] --> SYN["Synthesis -> gate netlist"]
  SYN --> PNR["Place & route"]
  PNR --> TIM["Timing analysis (does it meet T_clk?)"]
  TIM --> BIT["FPGA bitstream / ASIC layout"]
```

1. **Synthesis** maps your RTL to the target's primitives (LUTs+FFs on an FPGA;
   standard cells on an ASIC).
2. **Place and route** decides where each element goes and how wires connect.
3. **Static timing analysis** checks every register-to-register path meets
   $T_{clk} \ge t_{cq} + t_{logic} + t_{su}$ - the setup equation from the
   Intermediate course, now over *real* wire delays. You give it **constraints**
   (clock period, I/O timing); it reports the worst path (**critical path**).
4. The result is an FPGA **bitstream** or an ASIC **layout** sent to a fab.

> **Practical insight:** "it simulates" is not "it works." A design can pass
> CocoTB and still **fail timing** at the target clock. Read the timing report,
> find the critical path, and pipeline or restructure it - timing closure is a
> real, iterative part of the job.

**Next:** where all of this ships - applications.
