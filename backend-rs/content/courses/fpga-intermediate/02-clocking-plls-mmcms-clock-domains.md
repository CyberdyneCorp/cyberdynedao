# Clocking: PLLs, MMCMs & clock domains

A board gives you one or two oscillators; a design needs *many* related clocks -
a 100 MHz logic clock, a 148.5 MHz pixel clock, a 200 MHz DDR clock. **PLLs** and
**MMCMs** (Mixed-Mode Clock Managers) synthesize them, and dedicated **clock
trees** distribute them with low skew.

## PLL / MMCM: multiply and divide a clock

A PLL locks an output to the input and produces

$$f_{out} = f_{in}\,\frac{M}{D \cdot O},$$

where $M$ multiplies, $D$ is the input divide, and $O$ the output divide. By
choosing $M, D, O$ you reach almost any frequency. Slide $M$:

```plot
{"title": "PLL output frequency = fin * M / (D*O), fin=100 MHz (slide M)", "xLabel": "output divider O", "yLabel": "output frequency (MHz)", "xRange": [1, 16], "yRange": [0, 800], "grid": true, "controls": [{"name": "M", "range": [4, 64], "value": 12, "label": "feedback multiplier M"}], "functions": [{"expr": "100*M/(1*x)", "label": "fout (MHz)"}]}
```

MMCMs add fine **phase shifting** and dynamic reconfiguration on top of the basic
PLL - used to align a clock with data (e.g. center a clock in a DDR data eye).

## Clock domains

A **clock domain** is the set of flip-flops driven by one clock. Logic *within* a
domain is checked by STA. The problem is signals that pass **between** domains:
the launch and capture clocks are unrelated, so STA cannot guarantee the setup/
hold window - which leads straight to metastability.

```mermaid
flowchart LR
  subgraph A["domain A (100 MHz)"]
    FA["logic"]
  end
  subgraph B["domain B (148.5 MHz)"]
    FB["logic"]
  end
  FA -->|crossing!| FB
```

## Clock-domain crossing (CDC) safely

You **never** let a multi-bit bus cross asynchronously and hope. The safe
patterns:

- **Single-bit control:** a **2-flip-flop synchronizer** (next lesson) lets
  metastability settle.
- **Multi-bit data:** an **asynchronous FIFO** (dual-clock, BRAM-based) or a
  **handshake**; encode counters in **Gray code** so only one bit changes at a
  time.

```systemverilog
// MMCM/PLL is instantiated, not inferred - vendor primitive (sketch):
// MMCME2_BASE #(.CLKFBOUT_MULT_F(12.0), .CLKOUT0_DIVIDE_F(8.0)) mmcm (...);
// -> 100 MHz * 12 / 8 = 150 MHz on CLKOUT0
```

```python
# Solve for PLL settings that hit a target frequency from a 100 MHz input.
fin, target = 100.0, 148.5
best = min(((M, O, abs(fin * M / O - target))
            for M in range(4, 65) for O in range(1, 17)),
           key=lambda t: t[2])
M, O, err = best
print(f"M={M}, O={O} -> {fin*M/O:.3f} MHz (error {err:.3f} MHz)")
```

**Real use:** an HDMI pipeline runs the video logic at the pixel clock and the
memory at the DDR clock, crossing between them through async FIFOs; a SmartNIC
crosses from the line-rate Ethernet clock to the PCIe clock the same way.

**Next:** quantifying the danger - metastability probability.
