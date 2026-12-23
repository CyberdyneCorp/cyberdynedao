# In a leaderless (Dynamo-style) store, each write goes to W replicas and each
# read queries R of N replicas. If W + R > N, the read set and write set must
# OVERLAP, so a read is guaranteed to see the latest write. Explore the knob.

N = 5     # total replicas per key

def classify(N, W, R):
    strong = (W + R > N)
    # Writes succeed while at most (N - W) replicas are down; reads while (N - R) down.
    write_fault_tolerance = N - W
    read_fault_tolerance = N - R
    return strong, write_fault_tolerance, read_fault_tolerance

configs = [
    (1, 1),   # fast, highly available, but stale reads possible
    (5, 1),   # durable + fast reads, slow/fragile writes
    (1, 5),   # fast writes, slow/fragile reads
    (3, 3),   # balanced quorum (majority)
    (2, 4),
    (4, 2),
]

print("N =", N, "replicas per key")
print("W  R   overlap?   tolerates (write/read failures)")
for W, R in configs:
    strong, wft, rft = classify(N, W, R)
    label = "STRONG " if strong else "stale  "
    print(" ", W, " ", R, "  ", label, "  W tolerates", wft, "down,  R tolerates", rft, "down")

print()
print("W + R > N  => the read quorum overlaps the write quorum => strong reads.")
print("W=R=3 (majority) is the common balanced choice: strong, tolerates 2 failures.")
