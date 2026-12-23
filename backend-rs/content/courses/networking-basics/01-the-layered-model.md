# The layered model

Networking is built as **layers**, each solving one problem and offering a clean
service to the layer above. The practical **TCP/IP** model has 4–5 layers
(the academic **OSI** model splits them into 7):

```
Application   HTTP, DNS, SSH        "what the data means"
Transport     TCP, UDP              "end-to-end delivery, ports"
Network       IP                    "addressing & routing between networks"
Link          Ethernet, Wi-Fi       "one hop, MAC addresses"
Physical      cables, radio         "bits on the wire"
```

The magic is **encapsulation**: each layer wraps the layer above in its own
header, like nesting envelopes:

```
[ Ethernet [ IP [ TCP [ HTTP data ] ] ] ]
```

Your browser hands HTTP to TCP, which adds a TCP header (ports, sequence
numbers) and passes it to IP, which adds source/dest IP addresses, which the
link layer wraps with MAC addresses for the next hop. At the receiver, each
layer **strips its header** and passes the payload up.

Why layer at all? **Separation of concerns**: IP doesn't care if you're using
Wi-Fi or fibre; HTTP doesn't care how packets are routed. You can swap Wi-Fi for
Ethernet, or HTTP/1.1 for HTTP/3, without touching the other layers. This is the
single most important idea in networking — everything else hangs off it.
