# Advanced verification with CocoTB

Directed tests (drive a value, check a value) miss corner cases. Modern
verification is **constrained-random** with **self-checking** scoreboards and
**coverage** - and CocoTB does it all in Python.

```python
import cocotb, random
from cocotb.clock import Clock
from cocotb.triggers import RisingEdge

@cocotb.test()
async def test_alu_random(dut):
    cocotb.start_soon(Clock(dut.clk, 10, units="ns").start())
    mismatches = 0
    seen_ops = set()                       # crude functional coverage
    for _ in range(1000):                  # 1000 random stimuli
        a  = random.randint(0, 255)
        b  = random.randint(0, 255)
        op = random.randint(0, 3)
        dut.a.value, dut.b.value, dut.op.value = a, b, op
        await RisingEdge(dut.clk)
        # reference model: the "golden" answer, in plain Python
        ref = (a + b, a - b, a & b, a | b)[op] & 0xFF
        if int(dut.result.value) != ref:
            mismatches += 1
        seen_ops.add(op)
    assert mismatches == 0, f"{mismatches} ALU mismatches"
    assert seen_ops == {0, 1, 2, 3}, f"coverage hole: only hit {seen_ops}"
```

The modern verification toolkit, all here:

- **Constrained-random stimulus** - `random` with constraints explores far more
  of the input space than hand-picked vectors.
- **Reference model / scoreboard** - compute the expected result independently
  and compare; the gap between model and DUT is a bug in one of them.
- **Coverage** - track *what you actually exercised* (which ops, which corner
  cases) so "all tests pass" means something.
- **Drivers & monitors** - reusable coroutines that speak a bus protocol, often
  organised with `cocotb.start_soon`, `Queue`, and `Combine`/`First`.
- **Assertions** - inline Python `assert`, or **SVA** (SystemVerilog Assertions)
  embedded in the design for protocol checks.

This mirrors **UVM** (the SystemVerilog verification methodology) but in Python -
which is why CocoTB has spread fast, especially in open-source and FPGA work.

> **Practical insight:** make tests **self-checking and random with a seed**.
> Print the seed on failure so any bug is reproducible - a test that needs a
> human to read the waveform doesn't scale.

**Next:** how your HDL becomes silicon - synthesis, FPGA vs. ASIC.
