# Given a page-reference string and a fixed number of frames, count page
# faults under FIFO (evict oldest loaded) vs LRU (evict least-recently-used).

refs = [7, 0, 1, 2, 0, 3, 0, 4, 2, 3, 0, 3, 2, 1, 2, 0, 1, 7, 0, 1]
frames = 3

def fifo_faults(refs, capacity):
    mem = []          # acts as a queue; front = oldest
    faults = 0
    for page in refs:
        if page not in mem:
            faults += 1
            if len(mem) >= capacity:
                mem.pop(0)          # evict the oldest
            mem.append(page)
    return faults

def lru_faults(refs, capacity):
    mem = []          # end = most recently used
    faults = 0
    for page in refs:
        if page in mem:
            mem.remove(page)        # refresh recency
            mem.append(page)
        else:
            faults += 1
            if len(mem) >= capacity:
                mem.pop(0)          # evict least recently used (front)
            mem.append(page)
    return faults

print("reference string length:", len(refs), " frames:", frames)
print("FIFO faults:", fifo_faults(refs, frames))
print("LRU  faults:", lru_faults(refs, frames))
print("\\nLRU exploits locality (recent = likely-soon-again), usually winning.")
