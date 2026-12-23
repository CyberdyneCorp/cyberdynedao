# Simulate two classic load-balancing strategies over the same request
# stream and watch how they distribute work. Pure builtins.

servers = ["s1", "s2", "s3"]

# 1) Round-robin: hand each request to the next server in rotation.
print("Round-robin:")
cursor = 0
for req in range(6):
    chosen = servers[cursor % len(servers)]
    cursor = cursor + 1
    print("  request", req, "->", chosen)

# 2) Least-connections: send each request to the server holding the fewest
#    active connections. 'cost' is how many in-flight units each request adds.
print("Least-connections (requests have different costs):")
active = {}
for s in servers:
    active[s] = 0
costs = [3, 1, 1, 2, 1, 3]      # request 0 is heavy, etc.
for req in range(6):
    best = servers[0]
    for s in servers:
        if active[s] < active[best]:
            best = s
    active[best] = active[best] + costs[req]
    print("  request", req, "(cost", costs[req], ") ->", best, " load now", dict(active))

print("final load:", dict(active))
# Round-robin ignores cost, so a run of heavy requests can pile onto one server;
# least-connections adapts to real load. Try changing 'costs'.
