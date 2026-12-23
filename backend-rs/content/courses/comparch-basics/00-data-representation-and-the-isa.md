# Data representation and the ISA

A computer only ever moves and transforms **bits**. Everything else -- numbers,
text, images, the program itself -- is an agreement about what those bits *mean*.

## Binary, hex, and two's complement

An $n$-bit unsigned word holds values $0 \dots 2^n - 1$. To represent negative
numbers nearly every machine uses **two's complement**: the top bit has weight
$-2^{n-1}$, so an 8-bit byte covers $-128 \dots 127$. Negating is "flip all bits
and add 1". Its great virtue: one adder handles both signed and unsigned.

$$\text{value} = -b_{n-1}\,2^{n-1} + \sum_{i=0}^{n-2} b_i\,2^{i}.$$

Word sizes are powers of two, so storage grows exponentially with bit width.
Slide the bit count and watch the addressable range explode:

```plot
{"title": "Addressable values vs word width 2^n (slide n)", "xLabel": "bit index", "yLabel": "place value 2^i", "xRange": [0, 16], "yRange": [0, 70000], "grid": true, "controls": [{"name": "n", "range": [1, 16], "value": 8, "label": "word width n (bits)"}], "functions": [{"expr": "(x<n)*pow(2,x)", "label": "weight of bit i (0 above n)"}]}
```

## The ISA: the contract between software and hardware

The **Instruction Set Architecture** is the visible interface a CPU promises to
programmers: its registers, its instructions and their encodings, the addressing
modes, and the memory model. The microarchitecture (how it's built) can change
wildly underneath while the ISA stays stable -- which is why a 2026 x86 chip
still runs 1990s binaries.

| Feature | RISC (e.g. RISC-V, ARM, MIPS) | CISC (e.g. x86) |
|---------|-------------------------------|-----------------|
| Instruction length | fixed (often 32-bit) | variable |
| Memory access | only load/store | many instructions touch memory |
| Instruction count | many simple ones | fewer, more complex ones |
| Decode | simple, pipeline-friendly | complex (often cracked into micro-ops) |

## Registers and addressing modes

**Registers** are the handful of fastest storage slots inside the CPU (RISC-V has
32). **Addressing modes** are the ways an instruction names its operand:

- **Immediate** -- a constant baked into the instruction.
- **Register** -- the operand is in a register.
- **Base + offset** -- `mem[reg + const]`, the workhorse for arrays and structs.
- **PC-relative** -- used for branches.

```c
/* C view: the compiler picks registers and addressing for you */
int sum(int *a, int n) {
    int s = 0;
    for (int i = 0; i < n; i++) s += a[i];  /* a[i] = base + offset */
    return s;
}
```

```python
# Python model of two's complement in a fixed word width
def to_signed(bits, n=8):
    return bits - (1 << n) if bits >= (1 << (n - 1)) else bits

print(to_signed(0b11111111))   # -1
print(to_signed(0b10000000))   # -128
```

**Next:** how an instruction physically executes -- the datapath.
