## MODIFIED Requirements

### Requirement: Signed, idempotent webhook fulfilment

The system SHALL accept `POST /api/v1/stripe/webhook` only with a valid
`Stripe-Signature` (HMAC, 300s tolerance); an invalid signature SHALL return
`400`. Without a signing secret every event SHALL be refused with `400`,
except in the `local` and `ci` environments. Handling SHALL be idempotent on the Stripe event id (a duplicate
returns `200` and fulfils nothing twice). On `checkout.session.completed` the
order SHALL become `PAID` and fulfilment SHALL run (training → enrollment;
license → issue key + email), unless the session is still `unpaid`: the order
then stays `PENDING` until `checkout.session.async_payment_succeeded` pays it or
`checkout.session.async_payment_failed` makes it `FAILED`. An order SHALL be
fulfilled once, whatever events arrive. A license email that cannot be sent
SHALL fail the request and store nothing, so that Stripe delivers the event
again. On a full `charge.refunded` the order SHALL become `REFUNDED` and
attached licenses revoked; a partial refund SHALL change nothing.

#### Scenario: Successful payment fulfils the order

- GIVEN a `PENDING` order for session `cs_123`
- WHEN a signed `checkout.session.completed` for `cs_123` arrives
- THEN the order becomes `PAID` and its product is fulfilled

#### Scenario: Duplicate webhook event

- GIVEN an event id already processed
- WHEN the same event is delivered again
- THEN the system SHALL respond `200` and fulfil nothing a second time

#### Scenario: Bad signature

- GIVEN a request with an invalid `Stripe-Signature`
- WHEN it reaches the webhook
- THEN the system SHALL respond `400`

#### Scenario: Oversized payload is capped

- GIVEN a request body larger than the webhook size cap (256 KiB)
- WHEN it reaches the webhook
- THEN the system SHALL respond `413` before the signature is verified

#### Scenario: Delayed payment

- GIVEN a `PENDING` order whose checkout completes with payment status `unpaid`
- WHEN `checkout.session.completed` arrives
- THEN the order stays `PENDING` and nothing is fulfilled until `checkout.session.async_payment_succeeded` arrives

#### Scenario: Partial refund

- GIVEN a `PAID` license order
- WHEN `charge.refunded` arrives for a charge that is not fully refunded
- THEN the order stays `PAID` and the license stays valid

#### Scenario: Signing secret missing in production

- GIVEN `ENVIRONMENT=production` and no `STRIPE_WEBHOOK_SECRET`
- WHEN any event arrives
- THEN the system SHALL respond `400` and change nothing

### Requirement: Buyer orders and licenses

The system SHALL expose `GET /api/v1/me/orders` and `GET /api/v1/me/licenses`
for the authenticated buyer, and allow an `editor` to revoke a license
(`POST /api/v1/admin/marketplace/licenses/{id}/revoke`). A license plaintext
key SHALL be returned only at issuance (via email), never on subsequent
reads. Revoking an already-revoked license SHALL return `409`,
and an unknown one `404`.

#### Scenario: List my licenses without plaintext

- GIVEN the buyer holds an issued license
- WHEN they GET `/api/v1/me/licenses`
- THEN the license is listed with no plaintext key
