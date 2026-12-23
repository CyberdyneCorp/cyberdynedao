# CocoTB for sequential logic

Testing sequential logic means **driving a clock** and checking outputs **across
clock cycles**. CocoTB makes this clean with a `Clock` and edge triggers.

```python
import cocotb
from cocotb.clock import Clock
from cocotb.triggers import RisingEdge

@cocotb.test()
async def test_counter(dut):
    # 1) Start a 10 ns clock on dut.clk
    cocotb.start_soon(Clock(dut.clk, 10, units="ns").start())

    # 2) Apply reset, synchronous to the clock
    dut.rst_n.value = 0
    dut.en.value = 0
    await RisingEdge(dut.clk)
    dut.rst_n.value = 1
    dut.en.value = 1

    # 3) Check it counts: a Python reference model alongside the DUT
    expected = 0
    for _ in range(20):
        await RisingEdge(dut.clk)          # wait one cycle
        expected = (expected + 1) % 256
        assert dut.count.value == expected, \
            f"cycle mismatch: dut={int(dut.count.value)} model={expected}"
```

The key pieces:

- **`Clock(dut.clk, 10, units="ns").start()`** with `cocotb.start_soon(...)`
  runs a free-running clock as a background coroutine.
- **`await RisingEdge(dut.clk)`** suspends the test until the next rising edge -
  the natural unit of time for synchronous logic.
- A **reference model** (the `expected` variable here) is just Python; for an
  FSM you'd mirror the states, for an ALU you'd compute the result, and compare
  every cycle. This "DUT vs. model" pattern is the backbone of real verification.

For an FSM you'd drive the inputs, `await RisingEdge`, and assert both the state
output and any Mealy outputs - exactly the same shape.

> **Practical insight:** check on the **right edge**. Read `dut` outputs after
> the clock edge (and after `Timer(1, units="ns")` if you need combinational
> settle) so you compare stable values, not mid-transition ones.

**Next:** datapaths, advanced HDL, and serious verification (Advanced course).
