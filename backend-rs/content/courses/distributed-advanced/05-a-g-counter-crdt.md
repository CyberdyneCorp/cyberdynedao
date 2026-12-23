# A G-Counter: each replica counts its OWN increments in its slot of a vector.
# merge = element-wise max; value = sum. Because merge is commutative,
# associative, and idempotent, replicas converge no matter the gossip order.

def value(vec):
    total = 0
    for x in vec:
        total = total + x
    return total

def merge(a, b):
    out = []
    for i in range(len(a)):
        out.append(max(a[i], b[i]))
    return out

# Three replicas (slots A=0, B=1, C=2) take increments independently, offline.
ra = [3, 0, 0]      # A incremented 3 times
rb = [0, 2, 0]      # B incremented 2 times
rc = [0, 0, 5]      # C incremented 5 times
print("replica states ->  A:", ra, " B:", rb, " C:", rc)

# Gossip happens in arbitrary orders; every order must reach the same state.
order1 = merge(merge(ra, rb), rc)
order2 = merge(rc, merge(rb, ra))
order3 = merge(merge(rb, rc), ra)
print("merge order 1:", order1, " value =", value(order1))
print("merge order 2:", order2, " value =", value(order2))
print("merge order 3:", order3, " value =", value(order3))

# Idempotent: re-merging an already-seen state changes nothing.
again = merge(order1, rc)
print("re-merging C again (idempotent):", again, " value =", value(again))

converged = order1 == order2 and order2 == order3 and order1 == again
print("all orders converged to the same state:", converged, "-> total count =", value(order1))
