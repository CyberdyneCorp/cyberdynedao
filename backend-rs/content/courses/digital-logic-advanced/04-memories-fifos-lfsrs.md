# Memories, FIFOs & LFSRs

## On-chip memory

FPGAs and ASICs have dedicated **RAM** blocks. You don't instantiate them by
name - you write a memory *pattern* and the tool **infers** block RAM:

```systemverilog
// Synchronous single-port RAM (infers block RAM)
module ram #(parameter int W = 32, D = 1024) (
  input logic clk, we,
  input logic [$clog2(D)-1:0] addr,
  input logic [W-1:0] din,
  output logic [W-1:0] dout
);
  logic [W-1:0] mem [D];
  always_ff @(posedge clk) begin
    if (we) mem[addr] <= din;
    dout <= mem[addr];          // registered read -> infers BRAM
  end
endmodule
```

## FIFOs: the universal glue

A **FIFO** (first-in first-out queue) buffers data between blocks that produce
and consume at different rates. An **asynchronous FIFO** (with Gray-coded
pointers through synchronizers) is the standard, safe way to move a *bus* across
clock domains - the bus-level answer to last course's synchronizer.

## LFSRs: cheap pseudo-randomness

A **linear-feedback shift register** is a shift register whose input is the XOR
of selected taps. With the right taps it cycles through all $2^n - 1$ nonzero
states - used for pseudo-random test patterns, scramblers, and CRCs:

```systemverilog
// 8-bit maximal-length LFSR (taps 8,6,5,4 -> x^8+x^6+x^5+x^4+1)
always_ff @(posedge clk)
  if (!rst_n) lfsr <= 8'h01;
  else lfsr <= {lfsr[6:0], lfsr[7]^lfsr[5]^lfsr[4]^lfsr[3]};
```

```vhdl
if rising_edge(clk) then
  lfsr <= lfsr(6 downto 0) & (lfsr(7) xor lfsr(5) xor lfsr(4) xor lfsr(3));
end if;
```

> **Practical insight:** match the memory *template* your vendor documents -
> a read that's registered vs. combinational, or an extra reset, decides whether
> you get fast block RAM or a pile of slow flip-flops. The HDL is a request the
> synthesizer must recognise.

**Next:** verifying it all - modern CocoTB.
