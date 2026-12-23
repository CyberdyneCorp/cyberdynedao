# Commercial constellations (Planet, Maxar)

Public missions give you free, medium-resolution, scheduled coverage. The
commercial sector fills two gaps the public fleet cannot: **daily
everywhere** and **very high resolution on demand**. Two companies define
the market.

**Planet** operates the largest imaging constellation ever flown -
**hundreds of small "Dove" satellites** in a line, each about the size of a
loaf of bread, that together **image the entire land surface every day** at
roughly 3 m. This is a different philosophy from a handful of exquisite
satellites: many cheap ones, refreshed often, giving a daily "scan" of the
planet. Planet also flies **SkySat** for higher-resolution (about 50 cm)
tasking.

**Maxar** takes the opposite approach - a few very capable satellites
(WorldView, GeoEye) delivering **sub-30 cm** imagery, the sharpest
commercially available. You do not get daily global coverage; you **task**
the satellite to point at a specific area, and it captures it on the next
suitable pass.

That distinction - **archive** versus **tasking** - is fundamental to
commercial imagery:

- **Archive** - already-captured imagery you can browse and buy now.
- **Tasking** - you request a fresh capture of an area on a future pass,
  paying for priority and a delivery window.

| Provider | Approach | Resolution | Cadence | Model |
|----------|----------|-----------|---------|-------|
| Planet Dove | Many small sats | ~3 m | Daily global | Subscription |
| Planet SkySat | High-res agile | ~50 cm | Tasked | Archive and tasking |
| Maxar WorldView | Few large sats | Under 30 cm | Tasked | Archive and tasking |

```mermaid
graph TD
    COMMERCIAL["Commercial imagery"] --> PLANET["Planet many small sats"]
    COMMERCIAL --> MAXAR["Maxar few large sats"]
    PLANET --> DAILY["Daily global at medium detail"]
    MAXAR --> VHR["Sub 30 cm very high resolution"]
    COMMERCIAL --> ARCHIVE["Archive buy existing"]
    COMMERCIAL --> TASKING["Tasking request new capture"]
```

Remember: reach for commercial when free public data is too infrequent or
too coarse. Planet when you need *every day*, Maxar when you need *every
detail* - and know whether you are buying from the archive or tasking a new
shot.
