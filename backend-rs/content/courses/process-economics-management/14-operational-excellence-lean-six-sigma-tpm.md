# Operational excellence (Lean, Six Sigma, TPM)

Once the plant is built and running, the economics depend on running it
**well** - high uptime, low waste, consistent quality. **Operational
excellence** is the discipline of continuous improvement, and three
methodologies dominate.

**Lean** targets **waste** (Japanese *muda*) - the eight wastes are often
remembered as **DOWNTIME**: Defects, Overproduction, Waiting, Non-utilised
talent, Transportation, Inventory, Motion, Excess processing. Lean tools
include value-stream mapping, 5S workplace organisation, and pull/just-in-
time flow. The goal: maximise value to the customer with minimum waste.

**Six Sigma** targets **variation**. Using the **DMAIC** cycle - Define,
Measure, Analyze, Improve, Control - and statistics, it drives defects
toward the six-sigma level of **3.4 defects per million opportunities**.
In a chemical plant that means tighter product spec, less off-spec
material, and fewer trips.

**Total Productive Maintenance (TPM)** targets **equipment
effectiveness**. Its headline metric is **OEE (Overall Equipment
Effectiveness) = Availability * Performance * Quality**. TPM moves from
reactive repair toward planned and operator-led autonomous maintenance so
equipment does not fail unexpectedly.

OEE, worked:

```text
OEE = Availability * Performance * Quality

  Availability = run time / planned time = 20 h / 24 h   = 0.833
  Performance  = actual rate / rated rate = 90 / 100 t/h = 0.900
  Quality      = good units / total units = 950 / 1000   = 0.950

  OEE = 0.833 * 0.900 * 0.950 = 0.712  ->  71 percent

World-class OEE is about 85 percent. The gap (loss) here is dominated by
downtime (availability), so TPM would target unplanned stops first.
```

```mermaid
graph TD
    OPEX2["Operational excellence"] --> LEAN["Lean cut waste"]
    OPEX2 --> SIX["Six Sigma cut variation"]
    OPEX2 --> TPM["TPM equipment uptime"]
    LEAN --> VALUE["More value less muda"]
    SIX --> DMAIC["DMAIC toward 3.4 dpmo"]
    TPM --> OEE["OEE availability performance quality"]
```

Remember: Lean removes waste, Six Sigma removes variation, TPM keeps the
equipment running - and OEE is the number that tells you how much capacity
you are actually capturing.
