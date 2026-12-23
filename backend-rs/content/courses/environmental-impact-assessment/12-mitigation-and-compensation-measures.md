# Mitigation and compensation measures

Once significant impacts are ranked, the EIA must show how they will be
**managed**. The organizing idea is the **mitigation hierarchy** - apply
the options in order, because it is always better to prevent harm than to
repair it:

1. **Avoid** - change the design, route or timing to prevent the impact
   entirely (reroute a road around a wetland). The strongest option.
2. **Minimize / reduce** - where impact cannot be avoided, shrink it
   (dust suppression, quieter equipment, fish ladders, timing works
   outside breeding season).
3. **Restore / rehabilitate** - repair the affected area after the fact
   (revegetate cleared slopes, recover degraded soil).
4. **Compensate / offset** - for the **residual** impact that remains,
   provide an equivalent gain elsewhere (protect or restore habitat of the
   same type, in Brazil via the *compensacao ambiental* of SNUC Law
   9985/2000).

Each measure is classified as **preventive**, **corrective**,
**mitigating** or **compensatory**, and each is tied to the specific
impact it addresses and to a responsible party.

A worked mapping from impact to measure to residual:

```text
IMPACT                    | HIERARCHY   | MEASURE                     | RESIDUAL
--------------------------|-------------|-----------------------------|----------
Wetland loss (routing)    | Avoid       | Reroute 800 m north          | none
Construction dust         | Minimize    | Water haul roads, cover loads| low
Cleared slope erosion     | Restore     | Revegetate, silt fences      | low
Permanent forest loss 12 ha| Compensate | Protect 24 ha same biome     | offset
```

Note the **offset ratio**: 12 ha lost is compensated with 24 ha protected
(a 2:1 ratio) because protected land is not identical in quality or
certainty to what was lost. Offsets are a last resort, never a licence to
skip avoidance.

Compensation for protected areas in Brazil is calculated as a percentage
of project cost:

```text
Environmental compensation (SNUC) = project_investment * degradation_factor
example: R$ 50,000,000 * 0.5 percent = R$ 250,000 to conservation units
```

```mermaid
graph TD
    IMP["Significant impact"] --> AVOID["Avoid redesign"]
    AVOID --> MIN["Minimize reduce"]
    MIN --> REST["Restore rehabilitate"]
    REST --> RESID["Residual impact"]
    RESID --> COMP["Compensate offset"]
    COMP --> NETGAIN["No net loss goal"]
```

Remember: work the hierarchy top-down - avoid first, compensate last. Only
the residual impact that survives avoidance, minimization and restoration
should ever be offset.
