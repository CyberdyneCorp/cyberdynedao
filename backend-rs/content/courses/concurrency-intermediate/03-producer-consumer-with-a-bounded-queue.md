# Producers add work to a shared QUEUE; consumers take it off. A BOUNDED queue
# decouples their speeds and gives backpressure: producers WAIT when it's full,
# consumers WAIT when it's empty. Simulate a schedule and watch the queue. Builtins.

capacity = 3
buffer = []
blocked_producers = 0
blocked_consumers = 0

# A schedule of operations from several producers/consumers, interleaved.
schedule = [
    ("produce", "a"), ("produce", "b"), ("produce", "c"),
    ("produce", "d"),                       # queue full (3) -> producer blocks
    ("consume", None), ("consume", None),
    ("produce", "d"), ("produce", "e"),
    ("consume", None), ("consume", None), ("consume", None),
    ("consume", None),                      # queue empty -> consumer blocks
]

for action, item in schedule:
    if action == "produce":
        if len(buffer) >= capacity:
            blocked_producers = blocked_producers + 1
            print("  produce", item, "-> BLOCKED (full, backpressure)")
        else:
            buffer.append(item)
            print("  produce", item, "-> queue", buffer)
    else:
        if len(buffer) == 0:
            blocked_consumers = blocked_consumers + 1
            print("  consume  -> BLOCKED (empty)")
        else:
            got = buffer.pop(0)
            print("  consume", got, "-> queue", buffer)

print()
print("blocked producers:", blocked_producers, " blocked consumers:", blocked_consumers)
print("the bounded queue throttles the fast side to the slow side — backpressure.")
