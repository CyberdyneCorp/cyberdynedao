# Flash ADC

The **flash** (or parallel) ADC is the fastest architecture: it compares the
input against **all** thresholds at once. An $N$-bit flash uses a resistor string
of $2^N - 1$ taps, each feeding a comparator, and a **thermometer-to-binary**
encoder collapses the comparator outputs into a code — in a single clock cycle.

```mermaid
flowchart LR
  VIN["analog input"] --> CMP["2^N - 1 comparators vs resistor-string taps"]
  CMP --> TH["thermometer code"]
  TH --> ENC["priority / thermometer-to-binary encoder"]
  ENC --> OUT["N-bit code"]
```

The price is **exponential**: the comparator and resistor count doubles with
every bit. An 8-bit flash needs 255 comparators; 10 bits is already 1023. That
makes flash hot, power-hungry and area-expensive, so it tops out around 6-8 bits.

Where it wins: **speed**. GHz-class oscilloscopes and the back-end stages of
pipelined ADCs use small flash sub-converters because nothing resolves a few
bits faster. The classic engineering trade — latency vs hardware — is at its
extreme here.

**Next:** the opposite trade — one comparator, many cycles: the SAR ADC.
