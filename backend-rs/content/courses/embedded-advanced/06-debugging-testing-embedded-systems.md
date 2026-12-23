# Debugging & testing embedded systems

Embedded bugs hide where you cannot see: a race in an ISR, a stack overflow, a
glitch on a bus. A toolbox of techniques makes the invisible visible.

## On-chip debugging: SWD / JTAG

**SWD** (Serial Wire Debug, 2 pins) and the older **JTAG** give a debugger
(through a probe like ST-Link or J-Link) direct control of the CPU: set
**breakpoints**, single-step, read/write memory and registers, and inspect the
live system. It is the closest thing to a desktop debugger for firmware.

## printf and logging

The humble **`printf` over UART** (or SWO/ITM trace, or RTT) is still the most-
used tool: sprinkle prints, watch the flow. Cheap, but it changes timing - a
print inside a tight ISR can break the very bug you are chasing.

## The logic analyzer and oscilloscope

A **logic analyzer** captures many digital lines over time - indispensable for
decoding SPI/I2C/UART traffic and catching glitches. An **oscilloscope** shows
analog detail (ringing, noise, rise times). They show you what the chip *really*
did, not what you think it did.

## Testing: from unit tests to HIL

| Level | What | Where it runs |
|-------|------|---------------|
| **Unit tests** | pure logic (parsers, FSMs, math) | on your PC (host) |
| **Integration** | driver + peripheral on the chip | on target |
| **HIL** (hardware-in-the-loop) | firmware vs a simulated plant/world | target + simulator |

The trick that makes embedded testable: **separate logic from hardware**. Push
register pokes behind a thin driver layer so the business logic (a protocol
parser, a control law, a state machine) is plain C you can unit-test on a PC -
exactly like the labs in this course.

```c
// Host unit test (e.g. Unity/Ceedling): logic with no hardware dependency
void test_parser_rejects_bad_checksum(void) {
    Frame f;
    TEST_ASSERT_FALSE(parse_frame(bad_bytes, sizeof bad_bytes, &f));
}
```

```python
# Same logic, tested in pytest on the host - no MCU required
def test_parser_rejects_bad_checksum():
    assert parse_frame(bad_bytes) is None
```

Test coverage of the testable (host) logic climbs fast with a handful of cases,
while pure on-target bugs need the probe and analyzer - so push as much logic to
the host as you can:

```plot
{"title": "Bugs caught vs host unit tests written (diminishing returns)", "xLabel": "host unit tests", "yLabel": "logic bugs caught (%)", "xRange": [0, 40], "yRange": [0, 100], "grid": true, "controls": [{"name": "rate", "range": [0.05, 0.3], "value": 0.12, "label": "catch rate per test"}], "functions": [{"expr": "100*(1 - exp(-rate*x))", "label": "cumulative bugs caught"}]}
```

> **Practical insight:** the fastest embedded teams keep firmware logic
> hardware-independent and unit-test it on the host in CI, reserving the
> debugger, analyzer, and HIL rig for the genuinely hardware-coupled bugs.

**Next:** the theory that guarantees deadlines - real-time scheduling.
