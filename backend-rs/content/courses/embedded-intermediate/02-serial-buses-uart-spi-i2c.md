# Serial buses: UART, SPI & I2C

Chips talk to each other (and to your PC) over a handful of **serial buses**.
Three dominate embedded; knowing when to use which is core skill.

## UART - asynchronous, point to point

**UART** sends bytes over a single wire each way (TX, RX) with **no shared
clock** - both ends just agree on a **baud rate** (e.g. 115200 bit/s). Each byte
is framed: a start bit, 8 data bits, optional parity, and a stop bit.

$$t_{byte} \approx \frac{10}{\text{baud}} \;\text{seconds (8N1: 1 start + 8 data + 1 stop)}.$$

Higher baud = shorter byte time, so throughput rises with baud rate:

```plot
{"title": "UART byte time vs baud rate (8N1 = 10 bits/byte)", "xLabel": "baud rate (kbit/s)", "yLabel": "time per byte (us)", "xRange": [9.6, 460.8], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "10000/x", "label": "t_byte = 10 / baud"}]}
```

It is great for debug consoles, GPS modules, and chip-to-PC links - but only two
devices, and a baud-rate mismatch garbles everything.

## SPI - fast, synchronous, full duplex

**SPI** uses a shared **clock (SCLK)** from one controller plus **MOSI**, **MISO**,
and one **chip-select (CS)** per peripheral. Data shifts in and out on clock
edges - so it is **full duplex** and **fast** (tens of MHz). Cost: a wire per
peripheral for CS, and no built-in acknowledgement.

```mermaid
flowchart LR
  C["controller"] -->|SCLK| P1["sensor"]
  C -->|MOSI| P1
  P1 -->|MISO| C
  C -->|CS1| P1
```

Use it for SD cards, displays, fast ADCs/DACs, and radios - anything
high-throughput.

## I2C - two wires, many devices, addressed

**I2C** needs only **two wires** (SDA data, SCL clock, both open-drain with
pull-ups) and puts many devices on the same bus, each with a **7-bit address**.
A transaction is: start, address + R/W, then bytes each **acknowledged** by the
receiver, then stop.

| Bus | Wires | Clock | Speed | Best for |
|-----|-------|-------|-------|----------|
| **UART** | 2 (+gnd) | none (async) | low-med | PC/debug, GPS, modems |
| **SPI** | 3 + 1 CS each | shared | very high | displays, SD, ADC, radio |
| **I2C** | 2 | shared | low-med | many small sensors on one bus |

```c
// I2C read of 1 byte from register reg of a 7-bit-address device (HAL-style)
uint8_t value;
HAL_I2C_Mem_Read(&hi2c1, dev_addr << 1, reg, 1, &value, 1, 100);
```

```python
# Same idea on a Linux/MicroPython-style I2C object:
value = i2c.readfrom_mem(dev_addr, reg, 1)   # read 1 byte from register `reg`
```

> **Practical insight:** pick by need - **I2C** when pins are scarce and many
> slow sensors share a bus, **SPI** when you need speed, **UART** for a simple
> two-party or PC link. Forgetting I2C pull-up resistors is the classic
> first-day bug.

**Next:** the timer's advanced tricks - capture, compare, and the watchdog.
