# Virtual memory, paging, and the TLB

**Virtual memory** gives every process the illusion of a large, private, contiguous
address space, while the hardware and OS map it onto whatever physical RAM is
free (and spill the rest to disk). It provides **isolation** (one process can't
touch another's memory), **relocation**, and the ability to run programs larger
than physical RAM.

## Paging

Memory is split into fixed-size **pages** (commonly 4 KB). A **page table** maps
each virtual page to a physical **frame**. A virtual address splits into a **page
number** (the table index) and a **page offset** (untouched):

$$\underbrace{\text{VPN}}_{\text{which page}} \;\Vert\; \underbrace{\text{offset}}_{\text{within page}} \;\to\; \text{PFN} \;\Vert\; \text{offset}.$$

```mermaid
flowchart LR
  VA["virtual address"] --> VPN["page number"]
  VA --> OFF["offset"]
  VPN --> PT["page table -> frame number"]
  PT --> PA["physical address"]
  OFF --> PA
```

## The TLB: caching translations

A page-table lookup is itself a memory access -- doing one per instruction would
be ruinous. The **Translation Lookaside Buffer (TLB)** is a small, fast cache of
recent virtual-to-physical translations. A **TLB hit** translates in ~1 cycle; a
**TLB miss** walks the page table (slow), and a **page fault** (page not in RAM
at all) traps to the OS to load it from disk.

The effective translation time depends heavily on the TLB hit rate -- slide it:

```plot
{"title": "Translation cost vs TLB hit rate (slide walk cost)", "xLabel": "TLB hit rate", "yLabel": "avg translation time (cycles)", "xRange": [0.8, 1], "yRange": [0, 30], "grid": true, "controls": [{"name": "walk", "range": [10, 100], "value": 40, "label": "page-walk cost (cycles)"}], "functions": [{"expr": "1 + (1-x)*walk", "label": "avg translation time"}]}
```

## Why huge pages help

A bigger page (2 MB "huge page") means each TLB entry covers more memory, so the
**TLB reach** grows and miss rates drop for large data sets -- a real tuning knob
for databases and ML workloads.

```c
/* Address breakdown for 4 KB pages (12-bit offset) */
unsigned vpn    = vaddr >> 12;      /* virtual page number */
unsigned offset = vaddr & 0xFFF;    /* low 12 bits, unchanged */
```

```python
# Virtual-to-physical translation model (4 KB pages)
PAGE_BITS = 12
page_table = {0: 7, 1: 3, 2: 9}     # vpn -> frame number
def translate(vaddr):
    vpn, off = vaddr >> PAGE_BITS, vaddr & ((1 << PAGE_BITS) - 1)
    return (page_table[vpn] << PAGE_BITS) | off
print(hex(translate(0x1ABC)))       # frame 3 + offset 0xABC
```

> **Practical insight:** virtual memory is why a crashing program takes down only
> itself, why `malloc` can hand out gigabytes that don't exist yet (lazy
> allocation), and why memory-mapped files work. The TLB is one of the most
> performance-critical caches in the machine.

**Next:** measuring it all honestly -- performance evaluation.
