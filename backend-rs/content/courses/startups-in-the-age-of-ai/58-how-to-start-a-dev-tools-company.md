# How To Start A Dev Tools Company

## Summary
Nicolas, a YC group partner and co-founder and CEO of Algolia, explains how to start a dev tools company across three phases: founding team and idea, prototype to MVP, and go-to-market. Dev tools are software that helps developers build products: IDEs like VS Code, APIs like Stripe, Twilio and Algolia, libraries and frameworks like React or LangChain, and infrastructure like AWS. YC has funded hundreds, including public companies GitLab and PagerDuty. Founding teams should be developers, since you are your own audience, and 74% of YC dev tools companies had only technical co-founders versus 45% of other companies, so you do not need a business founder. On ideas, build-time tools like documentation, QA and testing are obvious, noisy, nice-to-haves, while runtime ideas such as APIs are must-haves whose usage grows with customers, as with Stripe. Libraries are hard to monetize except via hosting, as Next.js does with Vercel. Crowded spaces like LLM observability demand differentiation, but the bigger mistakes are waiting for the perfect idea, sticking with a wrong one too long (50% of YC companies pivot), and hiring too early.

For the prototype, build quick and dirty, assume you will throw away 90% of the code, and aim to be 10x better on a tiny thing a niche cares about. Algolia began as a glorified autocomplete and closed a $2,000-a-month contract from a demo using only a command line and a simple web page. Find users through personalized outreach starting with your network, and launch repeatedly on Hacker News's Show HN, as Segment and Ollama did; do things that don't scale, like Stripe engineers implementing the product side by side with early customers.

On go-to-market, open source is essentially mandatory for libraries, frameworks, and tools touching sensitive data, and it builds awareness, differentiation (Supabase versus Firebase, PostHog versus Amplitude), and enterprise trust: Medplum's open source arguably shortened enterprise sales cycles by a year or more. Monetize via hosting or an open-core enterprise tier with SSO, audit logs and SLAs, but avoid charging for support, which rewards building complexity. Closed tools use usage-based pricing or good-better-best plans. Founders should sell themselves until roughly $1 million ARR, then hire technical salespeople; Algolia's called themselves product specialists, and PostHog's CTO leads sales. Show demos instead of decks: Algolia had no sales deck before $10 million ARR, and leaning technical won more deals. Marketing means being helpful in communities, launching often like Supabase's quarterly launch weeks, treating documentation as a first-class product written by developers, and having engineers do support, one of whom fixed and deployed a customer's bug in 20 minutes. Founders should lead marketing for a long time, since traditional CMOs rarely understand developers.

## Main ideas
- **All-technical founding teams work** — 74% of YC dev tools companies had only technical co-founders, and learning to sell is easier than teaching someone to speak to developers.
- **Runtime beats build time** — build-time ideas like docs and QA are crowded nice-to-haves, while runtime products like APIs are critical must-haves whose usage grows with the customer.
- **Start before the idea is perfect** — waiting is a mistake, 50% of YC companies pivot anyway, and doing the reps leads you to the right idea.
- **Prototype quick and dirty** — assume 90% of the code gets thrown away and be 10x better on a tiny thing; Algolia closed $2,000 a month from a command-line demo.
- **Launch early and often on Hacker News** — Show HN is the ideal venue, and Segment and Ollama both took off from repeated launches there.
- **Open source is a go-to-market** — mandatory for frameworks and sensitive data, it builds trust with enterprises and differentiates you, monetized through hosting or open-core tiers.
- **Founders sell until 1 million ARR** — no one else can sell your product early, and the first sales hires should be technical, like Algolia's product specialists.
- **Show, don't tell** — developers hate sales decks, so demo the product; Algolia had no deck before $10 million ARR.
- **Documentation and support are marketing** — docs should be first-class and written by developers, and engineers doing support delights users and improves the product.
- **Founders lead marketing** — traditional CMOs disappoint dev tools companies, and Algolia's best marketing came from engineers doing monthly marketing hacks.

## Mindmap
```mermaid
mindmap
  root((Dev Tools Startups))
    Founding
      All technical teams work
      Runtime beats build time
      Avoid crowded obvious ideas
      Start before perfect idea
    Prototype To MVP
      Quick and dirty builds
      Throw away most code
      10x better on niche
      Talk with users early
    Finding Users
      Personalized outreach first
      Launch on Hacker News
      Launch again and again
      Do unscalable things
    Open Source
      Must for frameworks
      Trust for enterprises
      Monetize hosting or core
      Avoid support revenue
    Sales
      Founders sell first
      Hire technical salespeople
      Show demos not decks
      Bottom up adoption
    Marketing
      Docs are marketing
      Engineers do support
      Be helpful in communities
      Founders lead marketing
```
