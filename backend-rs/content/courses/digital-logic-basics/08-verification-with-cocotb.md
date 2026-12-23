# Verification with CocoTB

A design you haven't tested is a design that doesn't work. **CocoTB**
(*coroutine co-simulation testbench*) lets you write the testbench in **Python**
instead of HDL: it drives the inputs of your HDL module (the **DUT**, device
under test) and checks the outputs, running on a simulator like **Verilator** or
**Icarus** underneath.

```mermaid
flowchart LR
  PY["Python test (CocoTB)"] -- drive inputs --> SIM["HDL simulator"]
  SIM --> DUT["DUT: your SystemVerilog / VHDL"]
  DUT -- read outputs --> SIM
  SIM -- values --> PY
  PY --> CHK{"assert == expected"}
```

## A first CocoTB test (for our 2:1 mux)

```python
import cocotb
from cocotb.triggers import Timer

@cocotb.test()
async def test_mux2(dut):
    # Drive every input combination and check the output.
    for sel in (0, 1):
        for d0 in (0, 1):
            for d1 in (0, 1):
                dut.sel.value = sel
                dut.d0.value = d0
                dut.d1.value = d1
                await Timer(1, units="ns")        # let values settle
                expected = d1 if sel else d0
                assert dut.y.value == expected, \
                    f"sel={sel} d0={d0} d1={d1}: got {dut.y.value}, want {expected}"
```

What's happening:

- **`@cocotb.test()`** marks an `async` coroutine as a test.
- **`dut`** is your module; `dut.sel.value = ...` drives a port, `dut.y.value`
  reads one.
- **`await Timer(...)`** advances simulated time so combinational outputs settle.
- a plain Python **`assert`** is your check - full Python is available (loops,
  randomness, models, even numpy).

Why teams love it: reuse Python's whole ecosystem, write **reference models** in
a few lines, and keep testbench skills portable across projects.

> **In this course we show the testbenches but don't run them** - executing
> CocoTB needs an HDL simulator on your machine (`pip install cocotb`, a
> `Makefile`, and Verilator/Icarus). The patterns here are exactly what you'd
> run there.

**Next:** circuits that remember - sequential logic (Intermediate course).
