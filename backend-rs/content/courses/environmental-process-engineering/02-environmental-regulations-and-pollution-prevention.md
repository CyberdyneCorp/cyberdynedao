# Environmental regulations and pollution prevention

Environmental engineering does not start at the end of the pipe - it
starts with the **law** and with a **hierarchy** that says the best waste
is the waste you never make. In the United States the backbone statutes
are the **Clean Water Act** (surface water discharges, via NPDES permits),
the **Clean Air Act** (air emissions), and **RCRA** (solid and hazardous
waste). A discharge **permit** sets numeric **limits** on what a stream
may contain; exceeding them is a violation.

The organizing principle is the **pollution prevention hierarchy**, most
preferred first:

- **Source reduction (prevention)** - change the process, chemistry, or
  inputs so the pollutant is not created. Cheapest and most effective.
- **Reuse and recycling** - keep materials in use instead of discarding.
- **Treatment** - if you must generate it, transform it into something
  less harmful before release.
- **Disposal** - the last resort: landfill or controlled release.

A permit limit is usually a **mass load**, not just a concentration -
because dilution is not treatment. The load is concentration times flow:

```text
Mass load  L = Q * C

Q = 2000 m3/day (flow)
C = 30 mg/L      (pollutant concentration)

Unit-consistent:  30 mg/L = 30 g/m3
L = 2000 m3/day * 30 g/m3 = 60000 g/day = 60 kg/day

Doubling the flow with clean water halves C but leaves L unchanged -
which is why permits cap the load, not just the concentration.
```

```mermaid
graph TD
    P1["Source reduction prevent"] --> P2["Reuse and recycle"]
    P2 --> P3["Treat before release"]
    P3 --> P4["Dispose as last resort"]
    LAW["Permit limits the load"] --> P3
```

Remember: comply with the permit, but climb the hierarchy - preventing a
kilogram of pollutant beats treating it every time.
