# Why W + R > N guarantees fresh reads: any read quorum must overlap any write
# quorum. We test the WORST case — writer touches the first W replicas, reader
# the last R — so they overlap only when W + R > N.

def reader_sees(n, w, r):
    # All replicas start at version 0. A new write (version 1) lands on the
    # first W replicas (worst-case placement). The reader queries the LAST R
    # replicas and returns the highest version it finds.
    versions = []
    for i in range(n):
        versions.append(0)
    for i in range(w):           # write v1 to replicas 0 .. w-1
        versions[i] = 1
    best = 0
    for i in range(n - r, n):    # read replicas n-r .. n-1
        if versions[i] > best:
            best = versions[i]
    return best

n = 5
print("N =", n, " (latest write is version 1)")
print(" W  R  W+R   reader sees   verdict")
for w, r in [(1, 1), (2, 2), (3, 3), (2, 4), (1, 5), (5, 1)]:
    seen = reader_sees(n, w, r)
    overlap = w + r > n
    verdict = "FRESH" if seen == 1 else "STALE"
    print(" ", w, " ", r, "  ", w + r, "    version", seen, "   ", verdict, "(overlap)" if overlap else "(no overlap)")

print()
print("Reads are FRESH exactly when W + R > N — the quorums are forced to overlap.")
