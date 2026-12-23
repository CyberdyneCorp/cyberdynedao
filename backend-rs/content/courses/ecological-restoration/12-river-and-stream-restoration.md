# River and stream restoration

Many rivers were straightened, dammed, dredged and cut off from their
floodplains for drainage and navigation. **River restoration** reverses
that - reconnecting the channel to its floodplain, restoring natural flow
and sediment, and rebuilding in-stream and riparian habitat. Modern
practice favors **process-based** restoration: fix the processes (flow,
sediment, connectivity) and let the river build its own form, rather than
imposing a fixed shape.

Common interventions:

- **Remeandering** - restoring sinuosity to a channelized reach, slowing
  water and recreating pools and riffles.
- **Floodplain reconnection and levee setback** - letting high flows spill
  onto the floodplain, storing water and trapping sediment.
- **Riparian buffers** - replanting the streambank corridor to shade the
  water, stabilize banks and filter runoff.
- **Barrier removal and fish passage** - removing or bypassing dams and
  culverts to restore migration and sediment transport.
- **Environmental flows** - releasing water to mimic the natural flow
  regime downstream of dams.

The **natural flow regime** - magnitude, frequency, duration, timing and
rate of change of flows - is the master variable. A widely used rule for
environmental flow is to protect a fraction of natural flow:

```python
# Simple environmental-flow (Tennant-style) check, monthly mean flows
def eflow_ok(natural_flow, released_flow, min_fraction=0.30):
    required = natural_flow * min_fraction
    return released_flow >= required, round(required, 1)

# Dam releases 8 m3/s in a month whose natural mean was 40 m3/s
ok, req = eflow_ok(40.0, 8.0)
print(ok, req)   # -> False 12.0  (needs >= 12 m3/s for good habitat)
```

Releasing only 8 m3/s where 12 m3/s (30 percent of natural) is the target
fails the environmental-flow check - habitat downstream is being starved.
The fix is to reshape the release schedule toward the natural regime, not
just raise a single number.

```mermaid
graph TD
    CHAN["Channelized degraded reach"] --> PROC["Restore processes"]
    PROC --> FLOW["Natural flow regime and eflows"]
    PROC --> SED["Sediment continuity barrier removal"]
    PROC --> CONN["Floodplain reconnection"]
    FLOW --> FORM["River rebuilds pools and riffles"]
    SED --> FORM
    CONN --> RIP["Riparian buffer shade and banks"]
    FORM --> HAB["Recovered aquatic habitat"]
    RIP --> HAB
```

Remember: restore the *processes* - flow, sediment and connectivity - and
the river builds and maintains its own healthy form, far more durably than
a fixed engineered channel shape.
