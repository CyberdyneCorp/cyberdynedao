# What an FPGA is: LUTs, flip-flops & the fabric

An **FPGA** (Field-Programmable Gate Array) is a chip full of **generic digital
hardware** that you *configure* into whatever circuit you want - and then
re-configure tomorrow into something else. Unlike a CPU, which runs instructions
on fixed hardware, an FPGA *becomes* the hardware.

## The three ingredients

| Block | What it is | What it does |
|-------|------------|--------------|
| **LUT** (look-up table) | a tiny memory addressed by inputs | implements **any** logic function of its inputs |
| **Flip-flop** | a 1-bit register | **stores** state, clocked each cycle |
| **Routing fabric** | a programmable mesh of wires + switches | wires blocks together |

A **LUT** is the magic. A $k$-input LUT is just a $2^k$-bit memory: feed the $k$
inputs as an address, read out the stored bit. By choosing the $2^k$ stored bits
you implement *any* truth table - AND, XOR, a 1-bit adder, anything. Modern
FPGAs use 6-input LUTs ($2^6 = 64$ config bits each).

A **CLB** (Configurable Logic Block, or "slice"/"logic element") packs a handful
of LUTs with their flip-flops and some carry logic. Tile millions of these,
weave the routing fabric through them, and you have an FPGA.

## How many functions can one LUT be?

A $k$-input LUT can be programmed into $2^{2^k}$ distinct functions - it explodes:

$$N(k) = 2^{2^k}.$$

```plot
{"title": "Distinct logic functions a k-input LUT can implement (log2 scale)", "xLabel": "LUT inputs k", "yLabel": "log2(number of functions) = 2^k", "xRange": [1, 6], "yRange": [0, 70], "grid": true, "functions": [{"expr": "2^x", "label": "log2 N = 2^k", "color": "#2563eb"}]}
```

A 2-input LUT is one of 16 functions; a 6-input LUT is one of $2^{64}$ - which is
why the 6-LUT is the universal building block.

## FPGA vs ASIC vs CPU

```mermaid
flowchart LR
  CPU["CPU: fixed HW, runs software, flexible but serial"] --> SPACE["the design space"]
  FPGA["FPGA: reconfigurable HW, parallel, fast to change"] --> SPACE
  ASIC["ASIC: custom silicon, fastest/cheapest at volume, frozen"] --> SPACE
```

- **CPU** - fixed hardware, infinitely reprogrammable in *software*, but executes
  mostly one instruction stream at a time.
- **FPGA** - the hardware itself is programmable; massively **parallel** and
  low-latency, reconfigurable in seconds, but lower clock speeds and higher
  per-unit cost than an ASIC.
- **ASIC** - hardware etched permanently in silicon; the fastest and cheapest *at
  high volume*, but millions of dollars and months to change one gate.

**Real uses today:** FPGAs sit in 5G base stations and network switches (line-rate
packet processing), in data-center SmartNICs (Microsoft put FPGAs in Bing/Azure
servers), in software-defined radio, in pro video gear, and in any product that
needs custom high-speed logic without ASIC volumes.

## Same idea, two languages

A 2-input LUT *is* a truth table. In RTL you describe the function; the tool maps
it onto a LUT:

```systemverilog
// A function the synthesizer will pack into one LUT.
module lut_demo (input logic a, b, c, output logic y);
  assign y = (a & b) | ~c;   // any boolean expr -> a LUT
endmodule
```

```python
# Model the same LUT as its stored truth table (8 bits for 3 inputs).
def lut3(a, b, c):
    return (a and b) or (not c)


table = [lut3(a, b, c) for a in (0, 1) for b in (0, 1) for c in (0, 1)]
print(table)  # the 8 config bits that program this LUT
```

**Next:** how RTL becomes a configured FPGA - the design flow.
