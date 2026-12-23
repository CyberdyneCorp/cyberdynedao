# Gossip spreads a rumour like an infection: each informed node tells others,
# so the informed set roughly DOUBLES per round -> ~log2(N) rounds to reach all.

n_nodes = 100
informed = 1            # patient zero
rounds = 0
history = [informed]

# Each round, every informed node successfully informs (about) one new node,
# so the informed count doubles until everyone knows.
while informed < n_nodes:
    informed = min(n_nodes, informed * 2)
    rounds = rounds + 1
    history.append(informed)

print("nodes in cluster:", n_nodes)
print("informed after each round:", history)
print("rounds to full dissemination:", rounds)

# Compare with log2(N): the theoretical lower bound on rounds.
import numpy as np
print("log2(N) =", round(float(np.log2(n_nodes)), 2), "-> gossip matches the ~log N bound")
print("Doubling each round is why gossip scales to huge clusters in a few rounds.")
