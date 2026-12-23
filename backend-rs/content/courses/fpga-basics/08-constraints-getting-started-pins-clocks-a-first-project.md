# Constraints & getting started: pins, clocks & a first project

RTL describes *logic*; it says nothing about *which physical pin* a signal uses
or *how fast the clock runs*. That information lives in a **constraints file** -
and without it, the tool cannot place your I/O or check timing.

## The two constraints you cannot skip

- **Pin (location + I/O standard)** - "signal `led` goes to package pin H5, at
  the 3.3 V LVCMOS standard." Get this wrong and you can drive a pin into a
  voltage it cannot tolerate.
- **Clock (period)** - "`clk` has a 83.33 ns period (12 MHz)." This is what STA
  measures every path against. No clock constraint means **no timing check** -
  the tool will happily ship a design that fails on the bench.

```mermaid
flowchart TB
  RTL["RTL ports"] --> XDC["constraints file (.xdc / .sdc)"]
  XDC --> LOC["pin location + I/O standard"]
  XDC --> CLK["create_clock period"]
  LOC --> BUILD["place & route"]
  CLK --> STA["timing analysis"]
```

A Vivado XDC snippet:

```systemverilog
// (XDC constraints, not RTL - but lives alongside it)
// set_property PACKAGE_PIN H5  [get_ports led]
// set_property IOSTANDARD LVCMOS33 [get_ports led]
// create_clock -name sysclk -period 83.33 [get_ports clk]
```

## The "blinky": every FPGA's hello-world

The first project is always a blinking LED: it proves the toolchain, the clock,
the pin map, and the board all work. Divide the clock down with a counter and
drive an LED from a high bit. The blink frequency from a clock $f_{clk}$ using bit
$b$ as the output is

$$f_{blink} = \frac{f_{clk}}{2^{\,b+1}}.$$

```plot
{"title": "Blinky LED rate vs which counter bit drives it (slide clock)", "xLabel": "counter bit b that drives the LED", "yLabel": "log2 of blink frequency (Hz)", "xRange": [16, 30], "yRange": [-12, 12], "grid": true, "controls": [{"name": "fclk_mhz", "range": [1, 100], "value": 12, "label": "clock frequency (MHz)"}], "functions": [{"expr": "log2(fclk_mhz*1000000) - (x + 1)", "label": "log2(blink Hz)"}]}
```

Slide the clock and pick the bit so the blink lands near 1 Hz (visible to the
eye).

## The second project: a UART

After blinky comes a **UART** transmitter - serialize a byte out one pin at a
fixed baud rate. It introduces a baud-rate clock divider, a shift register, and a
small FSM (start bit, 8 data bits, stop bit), and it lets the FPGA *talk* to a PC.

```systemverilog
// Generate a baud "tick" from the system clock by counting.
module baud_gen #(parameter int CLK = 12_000_000, BAUD = 115_200) (
    input  logic clk, output logic tick
);
  localparam int DIV = CLK / BAUD;
  logic [$clog2(DIV)-1:0] cnt = 0;
  always_ff @(posedge clk) begin
    if (cnt == DIV-1) begin cnt <= 0; tick <= 1'b1; end
    else              begin cnt <= cnt + 1; tick <= 1'b0; end
  end
endmodule
```

```python
# Predict the exact baud-rate error from integer clock division.
clk, baud = 12_000_000, 115_200
div = round(clk / baud)
actual = clk / div
error_pct = 100 * (actual - baud) / baud
print(f"divisor={div}, actual baud={actual:.0f}, error={error_pct:.2f}%")
```

**Real use:** every FPGA bring-up follows this ladder - blinky proves the clock
and toolchain, UART proves I/O and timing, then you add the real design. Pin and
clock constraints are not paperwork; they are how the design meets the physical
world.

**Next:** put it together - model resource utilization vs design size in code.
