# Authentication vs authorization

Two words people constantly confuse:

- **Authentication (authn)** — *who are you?* Proving identity.
- **Authorization (authz)** — *what may you do?* Granting permissions.

You authenticate **once**; you're authorized on **every** action.

## Factors of authentication

- **Something you know** — password, PIN.
- **Something you have** — phone, hardware key (TOTP, FIDO2).
- **Something you are** — fingerprint, face.

Combining two of different kinds is **multi-factor authentication (MFA)** — the
single highest-leverage control against account takeover, because a stolen
password alone is no longer enough.

## Authorization models

- **RBAC** (role-based) — permissions attached to roles (admin, editor, viewer).
- **ABAC** (attribute-based) — decisions from attributes (department, time,
  resource owner).

The cardinal rule is **least privilege**: every user, service, and token gets
the *minimum* access it needs, for the *shortest* time. Over-broad permissions
turn a small breach into a catastrophic one.
