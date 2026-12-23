# LDPC codes & belief propagation

**Low-density parity-check (LDPC)** codes are linear block codes whose parity-check
matrix $H$ is **sparse** — only a few 1s per row. Invented by Gallager in 1962,
ignored for 30 years, then rediscovered as another route to capacity. The sparsity
is what makes iterative decoding both possible and cheap.

An LDPC code is best pictured as a **Tanner graph**: a bipartite graph with one
**variable node** per code bit and one **check node** per parity equation, with an
edge wherever $H$ has a 1.

```mermaid
graph TB
  v1(("v1")) --- c1{{"c1"}}
  v2(("v2")) --- c1
  v2 --- c2{{"c2"}}
  v3(("v3")) --- c1
  v3 --- c2
  v4(("v4")) --- c2
  v4 --- c3{{"c3"}}
  v5(("v5")) --- c1
  v5 --- c3
  v6(("v6")) --- c3
```

Decoding is **belief propagation** (the sum–product algorithm): variable and check
nodes exchange soft *messages* (probabilities/LLRs) along the edges. Variable nodes
combine what the channel and their checks suggest; check nodes enforce the
parity constraints; iterate. Because the graph is sparse with few short cycles,
these local updates converge to the right answer with near-optimal performance.

LDPC codes match or beat turbo codes, decode with massive parallelism, and now
protect Wi-Fi (802.11n/ac/ax), 10G Ethernet, DVB-S2 satellite, SSDs and the 5G
data channel.

**Next:** the provably capacity-achieving newcomer — polar codes.
