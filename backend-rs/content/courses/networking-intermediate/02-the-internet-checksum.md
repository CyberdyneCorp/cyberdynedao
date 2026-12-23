# Every TCP/UDP/IP header carries a CHECKSUM so the receiver can detect
# corruption. It's a 16-bit one's-complement sum. Build it from bytes.

def internet_checksum(data):
    # Sum the data in 16-bit words.
    total = 0
    for i in range(0, len(data), 2):
        hi = data[i]
        lo = data[i + 1] if i + 1 < len(data) else 0
        word = (hi << 8) + lo
        total = total + word
    # Fold the carry bits back in (one's-complement add).
    while total > 0xFFFF:
        total = (total & 0xFFFF) + (total >> 16)
    return (~total) & 0xFFFF      # one's complement

message = [0x45, 0x00, 0x00, 0x3c, 0x1c, 0x46, 0x40, 0x00]   # bytes of a header
checksum = internet_checksum(message)
print("checksum:", hex(checksum))

# The receiver sums the data AND the checksum; a clean message totals 0xFFFF.
def verify(data, given):
    total = given
    for i in range(0, len(data), 2):
        total = total + ((data[i] << 8) + (data[i + 1] if i + 1 < len(data) else 0))
    while total > 0xFFFF:
        total = (total & 0xFFFF) + (total >> 16)
    return total == 0xFFFF

print("verifies clean:", verify(message, checksum))
# Flip one byte and it won't verify — that's how corruption is caught.
flipped = [message[0] ^ 0x01] + message[1:]
print("verifies after a bit flip:", verify(flipped, checksum))
