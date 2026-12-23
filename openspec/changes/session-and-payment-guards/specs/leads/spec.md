## MODIFIED Requirements

### Requirement: Public ask submission

The system SHALL accept `POST /api/v1/asks` from anonymous callers with a
captcha token. The captcha SHALL be verified before persistence; a rejected
captcha SHALL return `400` and persist nothing. With the Turnstile provider and
no secret configured, every token SHALL be rejected. Submissions SHALL be
rate-limited to 5 per 60 seconds per client IP; exceeding the limit SHALL
return `429`. A created ask SHALL start in status `NEW` and trigger a
notification.

#### Scenario: Valid submission

- GIVEN a valid captcha token
- WHEN a client POSTs `/api/v1/asks`
- THEN the ask is persisted with status `NEW` and a notification is sent

#### Scenario: Captcha rejected

- GIVEN a captcha token that fails verification
- WHEN a client POSTs `/api/v1/asks`
- THEN the system SHALL respond `400` and persist nothing

#### Scenario: Rate limit exceeded

- GIVEN 5 asks already submitted from an IP within 60 seconds
- WHEN a 6th ask is submitted from that IP
- THEN the system SHALL respond `429`
