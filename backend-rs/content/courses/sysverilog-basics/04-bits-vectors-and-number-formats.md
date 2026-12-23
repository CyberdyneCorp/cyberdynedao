# Bits, vectors, and number formats

Hardware is just bundles of wires. A **vector** `logic [N-1:0] x` is `N` wires you
can treat as one number -- but *how* you interpret those bits (unsigned vs signed)
changes the arithmetic the tool builds.

## Literals, width, and base

The form is `<width>'<base><value>`: `8'hFF`, `4'b1010`, `12'd255`. Sizing
literals avoids surprises when they meet wider or narrower signals.

```systemverilog
logic [7:0] a = 8'hA5;     // 1010_0101
logic [7:0] b = 8'b0000_1111;
logic [7:0] c = 8'd16;     // decimal 16
```

## Slicing and concatenation

```systemverilog
logic [31:0] word;
logic [7:0]  hi  = word[31:24];        // a byte slice
logic [15:0] swapped = {word[7:0], word[15:8]};  // concatenate to byte-swap
logic [31:0] rep = {4{8'hAB}};         // replication: AB_AB_AB_AB
```

## Signed vs unsigned is an interpretation

The same bit pattern is two different numbers. In an 8-bit code, `8'hFF` is `255`
unsigned but `-1` in two's complement. The high bit flips the sign and subtracts a
full `2^N`. Plot the two interpretations across a 4-bit code to see the wrap:

```plot
{"title": "4-bit code read as unsigned vs two's complement", "xLabel": "bit pattern (0..15)", "yLabel": "numeric value", "xRange": [0, 15], "yRange": [-9, 16], "grid": true, "functions": [{"expr": "x", "label": "unsigned", "color": "#2563eb"}, {"expr": "x - 16*(x >= 8)", "label": "two's complement", "color": "#dc2626"}]}
```

```systemverilog
// `signed` changes comparisons and the >>> arithmetic shift.
logic signed [7:0] s = -8'sd1;   // 8'hFF
logic [15:0] ext = {{8{s[7]}}, s};  // sign-extend by replicating the sign bit
```

> **Width gotcha:** mixing signed and unsigned in one expression makes the whole
> expression unsigned. Cast explicitly with `$signed(...)` / `$unsigned(...)` when
> the intent matters.

**Next:** adding memory -- sequential logic and the clock.
