# Process flowsheets and P&IDs

A process is communicated through a small family of drawings, each with a
different level of detail and a different audience.

- **Block Flow Diagram (BFD)** - boxes and streams; the concept.
- **Process Flow Diagram (PFD)** - the **main equipment**, the major
  process streams connecting them, and the key operating conditions. It
  carries a **stream table** listing flow, temperature, pressure and
  composition at each numbered stream. The PFD answers "what does the
  process do and what flows where?"
- **Piping and Instrumentation Diagram (P&ID)** - **everything** needed to
  build and operate: every pipe with its size and spec, every valve,
  every instrument and control loop, relief devices, and utility
  connections. The P&ID answers "how is it plumbed, measured and
  controlled?" It is the master reference for construction, operation and
  HAZOP safety reviews.

Equipment and instruments follow standard symbols and tags. Instrument
tags come from the **ISA-5.1** standard: a letter code plus a loop number.
For example **TIC-101** is a Temperature Indicating Controller on loop
101; **FT-204** is a Flow Transmitter on loop 204. The first letter is the
measured variable (T, F, L, P), the following letters the function
(Indicate, Record, Control, Transmit).

```text
ISA-5.1 instrument tag: [variable][function]-[loop]
  T I C - 101   Temperature Indicating Controller, loop 101
  F  T  - 204   Flow Transmitter, loop 204
  L  V  - 305   Level control Valve, loop 305
  P I  - 110    Pressure Indicator, loop 110
First letter = measured variable; next = function; number = loop.
```

A simple control loop as it appears in concept on a P&ID: a transmitter
measures, a controller compares to setpoint, a valve acts.

```mermaid
graph LR
    PROC["Process line"] --> FT["FT flow transmitter"]
    FT --> FIC["FIC flow controller"]
    FIC --> FV["FV control valve"]
    FV --> PROC
    SP["Setpoint"] --> FIC
```

Remember: BFD is the concept, PFD is what the process does with a stream
table, and the P&ID is the buildable, operable master - down to every
valve, instrument and ISA tag.
