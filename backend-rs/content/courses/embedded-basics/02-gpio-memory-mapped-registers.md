# GPIO & memory-mapped registers

The simplest peripheral is **GPIO** (General-Purpose Input/Output): a pin you
can drive high/low or read. It is how an MCU blinks an LED, reads a button,
toggles a relay, or bit-bangs a protocol.

## Memory-mapped I/O

There is no special "output" instruction. Peripherals appear as **registers at
fixed memory addresses** - writing a 32-bit word to address `0x48000014` sets
output pins. The **datasheet** (and "reference manual") gives you the map: a base
address per peripheral plus an offset and bit layout per register.

| Register | Job |
|----------|-----|
| **MODER** | direction: input / output / alternate / analog |
| **ODR** | output data: the level each pin drives |
| **IDR** | input data: the level read on each pin (read-only) |
| **BSRR** | atomic set/reset of individual bits |

## Bit manipulation: the heartbeat of firmware

You rarely write a whole register - you change **specific bits** while leaving
the rest alone. The three idioms, with `(1 << n)` selecting bit $n$:

```c
REG |=  (1u << n);   // set bit n      (turn on)
REG &= ~(1u << n);   // clear bit n    (turn off)
REG ^=  (1u << n);   // toggle bit n   (flip)
if (REG & (1u << n)) { /* bit n is high */ }
```

```python
reg |=  (1 << n)     # set bit n
reg &= ~(1 << n)     # clear bit n
reg ^=  (1 << n)     # toggle bit n
is_high = bool(reg & (1 << n))   # test bit n
```

## Blinking an LED (the embedded "hello world")

In C against the registers (conceptually, an STM32-style port):

```c
#define GPIOA_MODER (*(volatile unsigned*)0x48000000)
#define GPIOA_ODR   (*(volatile unsigned*)0x48000014)

GPIOA_MODER |=  (1u << (5 * 2));   // PA5 = output (01 in its 2-bit field)
GPIOA_ODR   |=  (1u << 5);         // LED on
GPIOA_ODR   &= ~(1u << 5);         // LED off
```

The `volatile` keyword is critical: it tells the compiler the value can change
outside the program (hardware), so it must **really** read/write memory every
time and not optimise the access away.

## Why bit math, visually

A single 8-bit register holds eight independent on/off lines. Slide which bit you
flip and see only that pin's value change:

```plot
{"title": "Setting bit n of a register lights only pin n (8-bit port)", "xLabel": "pin index", "yLabel": "pin level (after set bit n)", "xRange": [0, 7], "yRange": [-0.2, 1.4], "grid": true, "controls": [{"name": "n", "range": [0, 7], "value": 3, "label": "bit to set"}], "functions": [{"expr": "(round(x)==round(n))*1", "label": "pin = (index == n)"}]}
```

> **Practical insight:** use **BSRR** (a dedicated set/reset register) instead of
> read-modify-write on ODR when an interrupt might touch the same port - it is
> atomic and avoids a race.

**Next:** how the program actually starts running - bare metal.
