# Building a register file

A CPU's **register file** is a small, fast memory of `2^A` words. The classic
RISC shape has **two read ports** (to feed both ALU operands) and **one write
port** (to store a result) -- a "2R1W" file.

```systemverilog
module regfile #(
    parameter int W = 32,        // word width
    parameter int A = 5          // address width -> 32 registers
)(
    input  logic         clk,
    input  logic         we,           // write enable
    input  logic [A-1:0] ra1, ra2, wa, // two read addrs, one write addr
    input  logic [W-1:0] wd,            // write data
    output logic [W-1:0] rd1, rd2       // two read data
);
  logic [W-1:0] mem [0:(1<<A)-1];

  // Combinational (asynchronous) reads -- typical for a CPU regfile.
  assign rd1 = mem[ra1];
  assign rd2 = mem[ra2];

  // Synchronous write on the clock edge.
  always_ff @(posedge clk)
    if (we) mem[wa] <= wd;
endmodule
```

## Two subtleties that bite everyone

1. **Register zero.** In RISC-V/MIPS, `x0` is hardwired to zero. Force it on read:
   `assign rd1 = (ra1 == '0) ? '0 : mem[ra1];`
2. **Write-before-read in the same cycle.** If a port reads the same address being
   written this cycle, decide explicitly whether it sees the old or new value
   (bypass it if your pipeline needs the new one).

```mermaid
flowchart LR
  RA1["ra1"] --> RF["register file (2R1W)"]
  RA2["ra2"] --> RF
  WA["wa + wd + we"] --> RF
  RF --> RD1["rd1 -> ALU operand A"]
  RF --> RD2["rd2 -> ALU operand B"]
```

> **Synthesis note:** small register files map to flip-flops or distributed LUT
> RAM; large ones map to block RAM. The read-port style (sync vs async) decides
> which, so it affects timing -- check your target's guidelines.

**Next:** the unit that does the math -- an ALU with flags.
