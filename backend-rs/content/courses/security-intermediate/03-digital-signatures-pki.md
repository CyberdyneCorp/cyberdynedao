# Digital signatures & PKI

Encryption hides *content*; **signatures** prove *origin and integrity*.

To sign, you hash the message and encrypt the hash with your **private** key.
Anyone with your **public** key can decrypt it and check it matches the
message's hash. If it does, the message (a) came from you and (b) wasn't
altered. This gives **authenticity**, **integrity**, and **non-repudiation**
(you can't deny signing).

But how do you trust that a public key really belongs to who it claims? That's
**Public Key Infrastructure (PKI)**:

- A **Certificate Authority (CA)** signs certificates binding a public key to an
  identity (a domain, a person).
- Your device ships with a set of **trusted root CAs**.
- A certificate chains from the server up to a trusted root; each link is a
  signature you can verify.

This is the backbone of HTTPS, code signing, signed software updates, and
secure email. Its weak point is **trust**: a compromised or coerced CA can mint
fraudulent certificates — which is why **certificate transparency** logs and
pinning exist.
