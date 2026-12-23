# Caches, locality, and AMAT

Main memory is ~100x slower than the core. A **cache** is a small, fast SRAM that
holds recently and nearby-used data, exploiting **locality**:

- **Temporal locality** -- if you used an address, you'll likely use it again
  soon (loop counters, hot variables).
- **Spatial locality** -- if you used an address, you'll likely use its neighbours
  soon (arrays, instruction streams). Caches fetch a whole **block (line)** to
  capture this.

## Mapping: where can a block live?

- **Direct-mapped** -- each block has exactly one slot (`index = address mod
  #lines`). Cheap and fast, but two hot blocks that map to the same slot keep
  evicting each other (**conflict misses**).
- **Set-associative** -- each block may live in any of $w$ ways within its set. An
  $w$-way cache trades a little speed/power for far fewer conflict misses.
- **Fully associative** -- a block can go anywhere (no conflict misses, expensive).

```mermaid
flowchart LR
  ADDR["address"] --> TAG["tag"]
  ADDR --> IDX["index -> set"]
  ADDR --> OFF["block offset"]
  IDX --> SET["set: compare tag in each way"]
```

Higher associativity shrinks the miss rate with diminishing returns -- slide it:

```plot
{"title": "Miss rate vs associativity (diminishing returns), slide size", "xLabel": "associativity (ways)", "yLabel": "relative miss rate", "xRange": [1, 16], "yRange": [0, 0.12], "grid": true, "controls": [{"name": "kb", "range": [4, 64], "value": 16, "label": "cache size (KB)"}], "functions": [{"expr": "0.12*exp(-0.4*x)*16/kb + 0.005", "label": "miss rate model"}]}
```

## Hit, miss, and write policies

A **hit** is found in cache (fast); a **miss** must fetch the block from the next
level (slow), evicting a victim (LRU is the usual policy). On a write:

- **Write-through** -- write to cache *and* memory (simple, more memory traffic).
- **Write-back** -- write only to cache, mark the line **dirty**, flush on
  eviction (less traffic, the common choice).

## AMAT: the bottom line

**Average Memory Access Time** combines it all:

$$\text{AMAT} = t_{hit} + \text{miss rate} \times \text{miss penalty}.$$

Because the miss penalty is huge (~100 cycles), even a small miss rate dominates.
Slide the miss penalty and watch AMAT explode with a modest miss rate:

```plot
{"title": "AMAT = hit + miss_rate * penalty (slide penalty)", "xLabel": "miss rate", "yLabel": "AMAT (cycles)", "xRange": [0, 0.2], "yRange": [0, 25], "grid": true, "controls": [{"name": "pen", "range": [20, 200], "value": 100, "label": "miss penalty (cycles)"}], "functions": [{"expr": "1 + x*pen", "label": "AMAT"}]}
```

```c
/* Cache-friendly: stride-1 (row-major) walk hits spatial locality.
   Swapping the loops to column-major causes a miss almost every access. */
for (int i = 0; i < N; i++)
    for (int j = 0; j < N; j++)
        sum += A[i][j];   /* contiguous -> few misses */
```

```python
# AMAT model
def amat(t_hit, miss_rate, penalty):
    return t_hit + miss_rate * penalty
print(amat(1, 0.05, 100))   # 6.0 cycles
```

The tag/index/offset split from the diagram above is literally how the hit
signal is computed in RTL -- slice the address, compare the stored tag:

```systemverilog
// Direct-mapped cache hit: index selects a line, tag comparison decides hit.
module dm_cache_hit #(
    parameter int OFFSET = 6,                  // 64-byte line  -> bits [5:0]
    parameter int INDEX  = 8                   // 256 lines     -> bits [13:6]
)(
    input  logic [31:0] addr,
    input  logic        valid     [0:(1<<INDEX)-1],
    input  logic [31-OFFSET-INDEX:0] tag_array [0:(1<<INDEX)-1],
    output logic        hit
);
  logic [INDEX-1:0]           index;
  logic [31-OFFSET-INDEX:0]   tag;
  assign index = addr[OFFSET +: INDEX];        // middle bits pick the line
  assign tag   = addr[31 -: (32-OFFSET-INDEX)];// upper bits are the tag
  assign hit   = valid[index] && (tag_array[index] == tag);
endmodule
```

**Next:** giving every program its own private memory -- virtual memory.
