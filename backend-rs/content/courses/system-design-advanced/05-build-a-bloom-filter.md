# A Bloom filter: a bit array + k hashes. No false negatives, tunable false
# positives. We hand-roll k FNV-1a hashes (varying the seed) over a numpy
# bit array, then measure the false-positive rate empirically.

import numpy as np

def fnv1a(text, seed):
    h = (2166136261 ^ seed) & 0xFFFFFFFF
    for ch in text:
        h = (h ^ ord(ch)) & 0xFFFFFFFF
        h = (h * 16777619) & 0xFFFFFFFF
    return h

m = 200        # number of bits
k = 4          # number of hash functions
bits = np.zeros(m, dtype=int)

# Insert a set of members.
members = []
for i in range(30):
    members.append("member-" + str(i))
for word in members:
    for s in range(k):
        idx = fnv1a(word, s * 7919 + 1) % m
        bits[idx] = 1

print("bits set:", int(bits.sum()), "of", m)

# Query 30 known members (must ALL report present -> no false negatives) ...
present_hits = 0
for word in members:
    all_set = True
    for s in range(k):
        if bits[fnv1a(word, s * 7919 + 1) % m] == 0:
            all_set = False
            break
    if all_set:
        present_hits = present_hits + 1
print("known members reported present:", present_hits, "of", len(members), "(expect all)")

# ... and 1000 non-members; any 'present' is a FALSE POSITIVE.
false_pos = 0
trials = 1000
for i in range(trials):
    word = "stranger-" + str(i)
    all_set = True
    for s in range(k):
        if bits[fnv1a(word, s * 7919 + 1) % m] == 0:
            all_set = False
            break
    if all_set:
        false_pos = false_pos + 1
print("false positives:", false_pos, "of", trials, "=", round(100.0 * false_pos / trials, 1), "%")
print("no false negatives is GUARANTEED; the false-positive rate falls as m grows.")
