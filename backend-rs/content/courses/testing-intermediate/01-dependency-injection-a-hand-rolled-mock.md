# 'Mocking' isn't magic — it's just passing a fake that records calls.
# The key enabler is DEPENDENCY INJECTION: place_order receives its 'send'
# function (and where to record calls) instead of hard-coding a real emailer.

def place_order(send, calls, user, amount):
    if amount <= 0:
        raise ValueError("amount must be positive")
    send(calls, user, "Order confirmed: " + str(amount))   # use the injected sender
    return {"user": user, "amount": amount, "status": "placed"}

# A hand-rolled SPY: records every call instead of sending real email.
def spy_send(calls, to, body):
    calls.append((to, body))

# --- test: verify behaviour without sending real email ---
calls = []
result = place_order(spy_send, calls, "alice", 30)

assert result["status"] == "placed"              # state check
assert len(calls) == 1                             # interaction check
assert calls[0][0] == "alice"
print("order placed; emailer called with:", calls[0])

# Error path: no email should be sent on a bad order.
calls2 = []
try:
    place_order(spy_send, calls2, "bob", -5)
except ValueError:
    pass
assert calls2 == []                                # nothing sent
print("invalid order: emailer NOT called ✓")
