# An IPv4 address is just a 32-bit number. With bit operations you can derive
# the network, broadcast, and host count of any CIDR block. Press Run.

def ip_to_int(ip):
    parts = ip.split(".")
    value = 0
    for part in parts:
        value = value * 256 + int(part)   # shift left one octet, add it
    return value

def int_to_ip(value):
    octets = []
    for shift in [24, 16, 8, 0]:
        octets.append(str((value >> shift) & 255))
    return ".".join(octets)

ip = "192.168.1.10"
prefix = 24

addr = ip_to_int(ip)
# Mask = 'prefix' ones followed by (32-prefix) zeros.
mask = (0xFFFFFFFF << (32 - prefix)) & 0xFFFFFFFF
network = addr & mask
broadcast = network | (0xFFFFFFFF >> prefix)
host_bits = 32 - prefix
usable = (2 ** host_bits) - 2

print("address:  ", ip, "/", prefix)
print("netmask:  ", int_to_ip(mask))
print("network:  ", int_to_ip(network))
print("broadcast:", int_to_ip(broadcast))
print("first host:", int_to_ip(network + 1))
print("last host: ", int_to_ip(broadcast - 1))
print("usable hosts:", usable)
# Try /30 (a router link -> 2 hosts) or /16 (a big LAN -> 65534 hosts).
