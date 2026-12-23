# Inferring memory: RAM and ROM

You rarely instantiate memory by hand. Instead you write RTL in a shape the tool
**recognizes** and maps to a dedicated block RAM (BRAM) or ROM. Match the template
and you get fast, dense memory; deviate and you get a wall of flip-flops.

## Synchronous single-port RAM

The key is a **registered (clocked) read** -- that is what makes it a block RAM
rather than a register array:

```systemverilog
module sram #(
    parameter int W = 32,
    parameter int DEPTH = 1024
)(
    input  logic                       clk,
    input  logic                       we,
    input  logic [$clog2(DEPTH)-1:0]   addr,
    input  logic [W-1:0]               wd,
    output logic [W-1:0]               rd
);
  logic [W-1:0] mem [0:DEPTH-1];

  always_ff @(posedge clk) begin
    if (we) mem[addr] <= wd;
    rd <= mem[addr];          // registered read -> infers block RAM
  end
endmodule
```

## ROM from an initial block or a file

```systemverilog
module rom #(parameter int W = 8, DEPTH = 256) (
    input  logic [$clog2(DEPTH)-1:0] addr,
    output logic [W-1:0]             data
);
  logic [W-1:0] mem [0:DEPTH-1];
  initial $readmemh("rom_init.hex", mem);  // load contents at time 0
  assign data = mem[addr];
endmodule
```

## Memory map

```mermaid
flowchart LR
  ADDR["addr"] --> DEC["address decode"]
  DEC --> RAM["RAM block"]
  DEC --> ROM["ROM block"]
  DEC --> MMIO["memory-mapped I/O"]
```

> **Template discipline:** vendors publish exact "inference templates" for each
> RAM style (single-port, true dual-port, byte-enable). Copy them. A one-line
> change to the read can silently cost you the BRAM and blow your timing.

**Next:** make it fast -- pipelining RTL (Advanced course).
