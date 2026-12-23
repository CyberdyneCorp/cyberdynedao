## MODIFIED Requirements

### Requirement: Sessions and history

The system SHALL create a chat session (`POST /api/v1/chat/sessions`) for an
anonymous (`user_id = null`) or authenticated caller, and return its messages
in order (`GET /api/v1/chat/sessions/{id}`). An unknown session SHALL return
`404`. A session started by a signed-in user SHALL open
only for that user, for reading and for new messages; anyone else SHALL get
the same answer as for an unknown session. An anonymous session SHALL open for
whoever holds its id.

#### Scenario: Anonymous session

- GIVEN no auth token
- WHEN a client POSTs `/api/v1/chat/sessions`
- THEN a session is created with a null user and `201` is returned

#### Scenario: Unknown session history

- GIVEN a non-existent session id
- WHEN history is requested
- THEN the system SHALL respond `404`

#### Scenario: Someone else's session

- GIVEN a session started by a signed-in user
- WHEN another user, or an anonymous caller, reads it or posts a message to it
- THEN the system SHALL answer as for an unknown session and store nothing
