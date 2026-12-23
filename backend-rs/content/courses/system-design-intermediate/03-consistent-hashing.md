# Consistent hashing places nodes and keys on a hash 'ring'; each key goes
# to the next node clockwise. Adding/removing a node remaps only a small slice
# of keys, not (almost) all of them. We hand-roll an FNV-1a hash (no hashlib).

def fnv1a(text, seed):
    # 32-bit FNV-1a: deterministic, well-spread hash from a string.
    h = (2166136261 ^ seed) & 0xFFFFFFFF
    for ch in text:
        h = (h ^ ord(ch)) & 0xFFFFFFFF
        h = (h * 16777619) & 0xFFFFFFFF
    return h

keys = [
    "user1", "user2", "photo.jpg", "session-xyz", "cart42", "order99", "img-7",
    "doc-3", "invoice-2024", "avatar.png", "video-clip", "profile", "token-abc",
    "blob-xyz", "cache-key-7", "report.pdf", "thumbnail", "feed-item-3",
    "msg-4471", "upload-99",
]
vnodes = 80    # virtual nodes per server, for an even spread around the ring

# Build the ring for nodes A, B, C. Each node gets 'vnodes' points on the ring.
ring = []
for node in ["A", "B", "C"]:
    for v in range(vnodes):
        ring.append((fnv1a(node + "#" + str(v), 0), node))
ring.sort()

# Assign each key to the first node clockwise from its hash.
placement = {}
counts = {}
for pos, node in ring:
    counts[node] = 0
for key in keys:
    h = fnv1a(key, 0)
    chosen = ring[0][1]            # wrap-around default
    for pos, node in ring:
        if h <= pos:
            chosen = node
            break
    placement[key] = chosen
    counts[chosen] = counts[chosen] + 1
print("with nodes A,B,C ->", counts)

# Add node D and rebuild: only keys that now fall to D should move.
ring2 = []
for node in ["A", "B", "C", "D"]:
    for v in range(vnodes):
        ring2.append((fnv1a(node + "#" + str(v), 0), node))
ring2.sort()

placement2 = {}
counts2 = {}
for pos, node in ring2:
    counts2[node] = 0
for key in keys:
    h = fnv1a(key, 0)
    chosen = ring2[0][1]
    for pos, node in ring2:
        if h <= pos:
            chosen = node
            break
    placement2[key] = chosen
    counts2[chosen] = counts2[chosen] + 1
print("after adding D   ->", counts2)

moved = 0
for key in keys:
    if placement[key] != placement2[key]:
        moved = moved + 1
print("keys that moved when adding D:", moved, "of", len(keys))
print("(naive hash % N would have moved almost all of them)")
