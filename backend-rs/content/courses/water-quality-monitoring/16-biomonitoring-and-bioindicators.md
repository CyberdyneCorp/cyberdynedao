# Biomonitoring and bioindicators

Chemical sampling is a snapshot - it captures the water only at the
instant you dipped the bottle. **Biomonitoring** uses living organisms as
integrators: because they live in the water continuously, their community
reflects conditions over **weeks and months**, including pollution pulses
a monthly grab sample would miss.

A **bioindicator** is a species or community whose presence, absence, or
condition reveals environmental quality. The workhorses in rivers are
**benthic macroinvertebrates** - insect larvae, worms, snails, crustaceans
living on the bed - because different groups have different **sensitivity
to pollution**:

- **Sensitive (intolerant)** - mayflies, stoneflies, caddisflies (the
  **EPT** taxa). Their presence signals clean, well-oxygenated water.
- **Tolerant** - worms (oligochaetes) and midge larvae (chironomids)
  thrive even in organically polluted, low-oxygen water. A community of
  only these signals degradation.

Turning the community into a score uses a **biotic index**. Each taxon
gets a tolerance value; the assemblage yields an index compared to
reference conditions. A simple, robust example is the **percent EPT**:

```python
def percent_ept(ept_count: int, total_count: int) -> float:
    # fraction of the sample that is sensitive EPT taxa
    return ept_count / total_count * 100

# Worked example: 45 EPT out of 150 individuals
pct = percent_ept(45, 150)     # 30.0 percent
# high percent EPT -> good quality; low -> degraded
```

Other tools include the **BMWP** (Biological Monitoring Working Party)
score, diatom indices, and **bioassays** - controlled toxicity tests where
organisms (Daphnia, algae, fish) are exposed to a sample to measure lethal
or effect concentrations. Bioindicators and chemistry are complementary:
chemistry tells you **what** pollutant and how much; biology tells you the
**integrated ecological effect** over time.

```mermaid
graph TD
    SAMPLE["Sample the river bed community"] --> IDENTIFY["Identify macroinvertebrate taxa"]
    IDENTIFY --> SENSITIVE["Sensitive EPT taxa present"]
    IDENTIFY --> TOLERANT["Tolerant worms and midges"]
    SENSITIVE --> SCORE["Compute biotic index"]
    TOLERANT --> SCORE
    SCORE --> QUALITY["Ecological quality class"]
```

Remember: chemistry is a snapshot, biology integrates over time; sensitive
EPT taxa mean clean water, a tolerant-only community means degradation,
and a biotic index turns the living community into a quality class.
