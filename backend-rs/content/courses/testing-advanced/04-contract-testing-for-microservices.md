# Contract testing for microservices

When your system is many services talking over APIs, a classic gap appears: each
service's unit tests pass, but they break each other because their **API
expectations drift apart** (the provider renames a field; the consumer still
expects the old one). Full end-to-end tests across all services catch it but are
slow, flaky, and need everything deployed together.

**Contract testing** fills the gap. It verifies the **agreement (contract)**
between a **consumer** and a **provider** without running both at once:

- The **consumer** defines what it expects: "when I GET /users/1, I expect a JSON
  object with `id` and `name`." This generates a contract.
- The **provider** is tested against that contract: "does my real response
  satisfy every consumer's expectations?"

If the provider changes in a way that breaks a consumer's contract, *its* tests
fail — at build time, in isolation, before deployment. **Consumer-driven
contracts** (e.g. **Pact**) share these contracts via a broker so providers know
every consumer they must not break.

The payoff: the **confidence of integration testing** with the **speed and
independence of unit tests**, and teams can deploy services independently without
fear of silently breaking a downstream consumer. It's a cornerstone of testing
in a microservices/distributed architecture.
