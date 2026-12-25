## ADDED Requirements

### Requirement: Provider failures are not shown

When the language model refuses, cannot be reached, or stops before finishing
its answer, the system SHALL log the reason and tell the caller only that the
assistant is unavailable: as a `502`, or as an `error` event once a stream has
opened.

#### Scenario: The configured model was retired

- GIVEN the provider answers `404 model_not_found`
- WHEN a visitor sends a message
- THEN the answer says the assistant is unavailable, without the provider's text
- AND the log has the provider's text

#### Scenario: A stream is cut short

- GIVEN the provider's stream ends without its last event
- WHEN a visitor sends a message to the streaming endpoint
- THEN the last event is an `error`, not `done`

### Requirement: Tools with optional arguments

The system SHALL offer its tools so that the model can leave optional arguments
out, and SHALL return the model's own output to it together with the results of
the tools it asked for in that turn.

#### Scenario: An optional filter

- GIVEN a tool whose only argument is optional
- WHEN the model calls it without needing that argument
- THEN the call has no value for it
