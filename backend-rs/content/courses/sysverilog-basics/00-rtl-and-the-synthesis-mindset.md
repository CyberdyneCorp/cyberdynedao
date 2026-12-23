# RTL and the synthesis mindset

SystemVerilog is a **hardware description language (HDL)**. You are not writing a
program that runs step by step -- you are *describing hardware that exists all at
once*. The synthesis tool turns your description into a netlist of gates and
flip-flops. Getting this mindset right is the whole game.

## Register-Transfer Level (RTL)

RTL describes a circuit as **registers** (state that updates on a clock edge) and
the **combinational logic** between them. The synthesis flow maps that to silicon:

```mermaid
flowchart LR
  RTL["SystemVerilog RTL"] --> SYN["synthesis"]
  SYN --> NET["gate-level netlist"]
  NET --> PNR["place and route"]
  PNR --> CHIP["ASIC / FPGA bitstream"]
```

## A module is a block of hardware

A `module` has a name, a list of **ports** (its wires to the outside), and a body
that describes what the hardware does. Here is a 2-to-1 multiplexer two ways --
one structural, one behavioural; both synthesize to the same mux:

```systemverilog
// Behavioural: a conditional expression the tool maps to a mux.
module mux2 #(parameter int W = 8) (
    input  logic [W-1:0] a, b,
    input  logic         sel,
    output logic [W-1:0] y
);
  assign y = sel ? b : a;   // sel=0 -> a, sel=1 -> b
endmodule
```

## Three habits of the synthesis mindset

1. **Everything is concurrent.** Statements outside a procedural block all run at
   once -- order does not matter, unlike software.
2. **Describe hardware you can point to.** Every signal becomes a wire or a
   register. If you cannot say what gate a line of code builds, rethink it.
3. **Prefer the SystemVerilog intent keywords** -- `always_comb`, `always_ff`,
   `logic` -- over the legacy Verilog `reg`/`wire` and bare `always`. They let the
   tool *check* that you built what you meant.

**Next:** combinational logic -- the gates between the registers.
