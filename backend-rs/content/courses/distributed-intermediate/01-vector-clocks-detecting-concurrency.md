# Vector clocks let you tell causality from concurrency exactly. Each process
# keeps a vector; on receive, take element-wise max then bump your own entry.

order = ["P1", "P2", "P3"]
idx = {"P1": 0, "P2": 1, "P3": 2}
clock = {"P1": [0, 0, 0], "P2": [0, 0, 0], "P3": [0, 0, 0]}
mailbox = {}          # message -> vector stamped at send
snapshots = {}        # event label -> vector, so we can compare later

schedule = [
    ("P1", "local", None, "a"),
    ("P1", "send", "m1", "b"),     # b: P1 sends m1
    ("P2", "local", None, "c"),    # c: concurrent with b (independent)
    ("P2", "recv", "m1", "d"),     # d: P2 receives m1  (b -> d)
    ("P3", "local", None, "e"),    # e: concurrent with everything so far
]

for proc, kind, msg, label in schedule:
    if kind == "recv":
        incoming = mailbox[msg]
        merged = []
        for i in range(3):
            merged.append(max(clock[proc][i], incoming[i]))
        merged[idx[proc]] = merged[idx[proc]] + 1
        clock[proc] = merged
    else:
        clock[proc][idx[proc]] = clock[proc][idx[proc]] + 1
        if kind == "send":
            mailbox[msg] = list(clock[proc])
    snapshots[label] = list(clock[proc])
    print("event", label, "on", proc, "->", clock[proc])

def relate(a, b):
    le = True
    ge = True
    for i in range(len(a)):
        if a[i] > b[i]:
            le = False
        if a[i] < b[i]:
            ge = False
    if le and ge:
        return "equal"
    if le:
        return "a -> b (causal)"
    if ge:
        return "b -> a (causal)"
    return "a || b  (CONCURRENT)"

print()
print("b vs d:", relate(snapshots["b"], snapshots["d"]))   # send before its receive
print("b vs c:", relate(snapshots["b"], snapshots["c"]))   # independent -> concurrent
print("c vs e:", relate(snapshots["c"], snapshots["e"]))   # independent -> concurrent
