# A leader needs a MAJORITY of votes, which is why two majorities can't both
# form (they'd overlap) — no split brain. Here we tally votes under different
# partition scenarios. Pure builtins.

def run_election(nodes, reachable):
    # A candidate can collect a vote from each node it can reach (one vote each,
    # fresh term). It wins if it gathers a strict majority of the FULL cluster.
    majority = len(nodes) // 2 + 1
    votes = 0
    for node in nodes:
        if node in reachable:
            votes = votes + 1
    won = votes >= majority
    return votes, majority, won

nodes = ["n1", "n2", "n3", "n4", "n5"]

scenarios = [
    ("all reachable", ["n1", "n2", "n3", "n4", "n5"]),
    ("2 nodes partitioned away (3 reachable)", ["n1", "n2", "n3"]),
    ("only 2 reachable (minority)", ["n1", "n2"]),
    ("only the candidate reachable", ["n1"]),
]

print("cluster of", len(nodes), "nodes")
for name, reachable in scenarios:
    votes, majority, won = run_election(nodes, reachable)
    outcome = "LEADER elected" if won else "NO leader (quorum lost) -> retry next term"
    print(" ", name, ": got", votes, "of", majority, "needed ->", outcome)

print()
print("A minority partition can never reach a majority, so it cannot elect a")
print("leader -> no split brain. Availability is traded for single-leader safety.")
