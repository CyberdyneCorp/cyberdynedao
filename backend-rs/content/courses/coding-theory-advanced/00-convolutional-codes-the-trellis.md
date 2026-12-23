# Convolutional codes & the trellis

Unlike block codes, a **convolutional code** has **memory**: each output depends on
the current input *and* the last few inputs, held in a shift register. The encoder
slides over the stream, emitting more bits than it ingests (rate $k/n$, e.g. one
bit in → two bits out for a rate-$1/2$ code). The **constraint length** $K$ is how
many input bits influence each output.

Because the encoder is a small finite-state machine, its behaviour draws out as a
**trellis**: states down the side, time across, with edges for each input bit
labelled by the output bits. Every possible codeword is a **path** through the
trellis.

```mermaid
flowchart LR
  subgraph t0["time t"]
    A0["00"]
    B0["01"]
    C0["10"]
    D0["11"]
  end
  subgraph t1["time t+1"]
    A1["00"]
    B1["01"]
    C1["10"]
    D1["11"]
  end
  A0 -->|"0 / 00"| A1
  A0 -->|"1 / 11"| C1
  C0 -->|"0 / 10"| B1
  C0 -->|"1 / 01"| D1
  B0 -->|"0 / 11"| A1
  B0 -->|"1 / 00"| C1
  D0 -->|"0 / 01"| B1
  D0 -->|"1 / 10"| D1
```

Decoding becomes a **shortest-path** problem on this trellis: find the path whose
output best matches what was received. That is exactly what the Viterbi algorithm
does next.

**Next:** optimal trellis decoding — Viterbi.
