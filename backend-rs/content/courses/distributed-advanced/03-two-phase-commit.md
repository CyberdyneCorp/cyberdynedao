# Two-phase commit: the coordinator commits ONLY if every participant votes
# yes in the prepare phase; a single 'no' (or a timeout treated as no) aborts
# the whole transaction. Pure builtins.

def coordinator_decision(votes):
    # Phase 1 already happened; 'votes' are the prepare-phase replies.
    # Phase 2: commit iff the vote was unanimous 'yes'.
    decision = "COMMIT"
    for v in votes:
        if v != "yes":
            decision = "ABORT"
    return decision

scenarios = [
    ("all participants ready", ["yes", "yes", "yes"]),
    ("one cannot commit", ["yes", "no", "yes"]),
    ("a participant times out (treated as no)", ["yes", "yes", "timeout"]),
    ("all but one ready", ["yes", "yes", "yes", "no"]),
]

print("two-phase commit decisions:")
for name, votes in scenarios:
    decision = coordinator_decision(votes)
    print(" ", name)
    print("      prepare votes:", votes, "-> coordinator:", decision)

print()
print("Atomicity = all-or-nothing: any single 'no' aborts the whole transaction.")
print("Risk: between phases participants hold locks; a coordinator crash leaves")
print("them blocked and uncertain — which is why high-scale systems prefer sagas.")
