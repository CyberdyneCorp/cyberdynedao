# Smart metering & demand response

A **smart meter** replaces the spinning-disc meter with a digital device that
records consumption at fine intervals (every 15–30 min) and reports it over a
communications network — the backbone of **Advanced Metering Infrastructure
(AMI)**. It enables time-of-use pricing, outage detection and remote
connect/disconnect.

That fine data exposes the daily **load curve** — demand peaks in the morning and
again in the evening, with a midday solar-driven dip in many regions:

```plot
{"title": "Daily load curve: morning and evening peaks", "xLabel": "hour of day", "yLabel": "demand (GW)", "xRange": [0, 24], "yRange": [0, 12], "grid": true, "functions": [{"expr": "6 + 3*exp(-(x-8)^2/4) + 4*exp(-(x-19)^2/6) - 1.5*exp(-(x-14)^2/6)", "label": "system demand", "color": "#2563eb"}]}
```

**Demand response** flattens that curve: utilities signal customers (via price or
direct control) to shift or shed load at peak — pre-cooling buildings, delaying EV
charging, dimming non-critical loads. Shaving the evening peak avoids firing up
expensive, dirty "peaker" plants and defers grid upgrades.

**Next:** the rules that keep all this interconnected.
