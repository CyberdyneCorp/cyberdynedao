# Parameterization and generate

Good RTL is **reusable**: one module that works at any width or depth. Parameters
size it; `generate` builds repeated or optional structure.

## Parameters size a module

```systemverilog
// One adder definition serves 8, 16, 32, 64 bits.
module adder #(parameter int W = 8) (
    input  logic [W-1:0] a, b,
    output logic [W:0]   sum
);
  assign sum = a + b;
endmodule

// Instantiate with an override:
adder #(.W(32)) u_add32 (.a(x), .b(y), .sum(s));
```

## generate-for builds repeated hardware

`genvar` + `generate` elaborate a loop into *parallel* hardware (not a runtime
loop). Here is a ripple-carry adder built bit by bit:

```systemverilog
module ripple_adder #(parameter int W = 8) (
    input  logic [W-1:0] a, b,
    input  logic         cin,
    output logic [W-1:0] sum,
    output logic         cout
);
  logic [W:0] c;
  assign c[0] = cin;
  genvar i;
  generate
    for (i = 0; i < W; i++) begin : bit_slice
      assign sum[i]  = a[i] ^ b[i] ^ c[i];
      assign c[i+1]  = (a[i] & b[i]) | (c[i] & (a[i] ^ b[i]));
    end
  endgenerate
  assign cout = c[W];
endmodule
```

## generate-if includes hardware conditionally

```systemverilog
generate
  if (W > 16) begin : g_fast
    // instantiate a carry-lookahead block for wide adders
  end else begin : g_simple
    // ripple is fine for narrow ones
  end
endgenerate
```

> **Elaboration, not execution:** `generate` runs *once* at build time. The loop
> bound and `if` condition must be constants (parameters/localparams), because the
> tool is laying out physical hardware, not iterating at runtime.

**Next:** keep big designs clean -- interfaces, packages, and structs.
