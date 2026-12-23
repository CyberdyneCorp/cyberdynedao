# Verification: testbenches, assertions, and coverage

Most of the effort on a real chip is **verification**. SystemVerilog is also a
verification language: it drives stimulus, checks results, states properties, and
measures how much of the design space you exercised.

## A self-checking testbench

```systemverilog
module tb_alu;
  logic [31:0] a, b, y;
  logic [2:0]  op;
  alu dut (.a(a), .b(b), .op(op), .y(y), .zero(), .carry(),
           .negative(), .overflow());

  initial begin
    a = 32'd7; b = 32'd5; op = 3'b000; #1;   // add
    assert (y == 32'd12) else $error("add failed: got %0d", y);
    op = 3'b001; #1;                          // sub
    assert (y == 32'd2)  else $error("sub failed: got %0d", y);
    $display("all checks passed");
    $finish;
  end
endmodule
```

## Clock generation

```systemverilog
logic clk = 0;
always #5 clk = ~clk;   // a 100 MHz clock (10 ns period) in simulation
```

## SystemVerilog Assertions (SVA)

A **concurrent assertion** states a property that must hold every cycle -- the
tool checks it for you across the whole run:

```systemverilog
// After a request, a grant must arrive within 1 to 4 cycles.
property req_gnt;
  @(posedge clk) disable iff (!rst_n)
  req |-> ##[1:4] gnt;
endproperty
assert property (req_gnt) else $error("grant came too late");
```

## Functional coverage

Coverage answers "did we actually test it?" A `covergroup` records which cases the
stimulus hit:

```systemverilog
covergroup alu_cov @(posedge clk);
  coverpoint op { bins ops[] = {[0:4]}; }   // did we exercise every opcode?
endgroup
```

```mermaid
flowchart LR
  STIM["stimulus"] --> DUT["design under test"]
  DUT --> CHK["assertions + checks"]
  DUT --> COV["coverage"]
  COV --> DONE["coverage closure?"]
```

> **Coverage closure:** a passing testbench only proves the cases you ran worked.
> Coverage tells you *what fraction* of the intended behaviour you ran -- you sign
> off when both pass *and* coverage is full.

**You finished the track.** You can now describe combinational and sequential
logic, build FSMs and datapaths, parameterize and pipeline them, and verify the
result -- the full RTL-to-signoff loop.
