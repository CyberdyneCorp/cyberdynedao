# Incident reports & postmortems (past tenses)

When something breaks, you write a report describing what **happened**. This
means the **past tense**. Two past tenses do most of the work.

The **past simple** describes a finished action at a known time — add **-ed** to
regular verbs (and learn the irregular ones):

- [[keep]]"The service crashed at 14:30."[[/keep]] (crash → crashed)
- [[keep]]"We deployed a fix and restarted the server."[[/keep]]
- [[keep]]"The database ran out of connections."[[/keep]] (run → ran, irregular)

The **past continuous** (*was/were* + verb-**ing**) describes what was happening
*around* that moment — often the background to the problem:

- [[keep]]"Traffic was increasing when the server went down."[[/keep]]
- [[keep]]"Users were reporting timeouts during the incident."[[/keep]]

A clear postmortem has a standard structure. Each section uses the past tense:

- **What happened:** [[keep]]"At 14:30, the API started returning 500 errors."[[/keep]]
- **Impact:** [[keep]]"Around 20% of users could not log in for 15 minutes."[[/keep]]
- **Root cause:** [[keep]]"A bad config change reduced the connection pool to
  zero."[[/keep]]
- **Resolution:** [[keep]]"We reverted the change and the service recovered."[[/keep]]
- **Action items:** [[keep]]"We will add an alert for low connection counts."[[/keep]]

Two useful irregular verbs appear constantly in reports:
[[keep]]"go → went"[[/keep]] ([[keep]]"the service went down"[[/keep]]) and
[[keep]]"begin → began"[[/keep]] ([[keep]]"the errors began at noon"[[/keep]]).

A good postmortem is **blameless**: it describes *what* failed, not *who* is
guilty. Write [[keep]]"the config change caused the outage"[[/keep]], not
"Maria broke it". The goal is to learn, not to blame.
