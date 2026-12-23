# B2B Startup Metrics

## Summary
Tom Blomfield, YC group partner and Monzo founder, opens by comparing metrics to an airplane's instruments: without them you are flying blind. He has seen founders launch on Hacker News and Product Hunt with hundreds of users yet no idea whether they are new or returning, daily or weekly active, or churning instantly, so basic metrics should be built in before launch. Two warnings bracket the talk: the opposite extreme of a 500-metric pre-launch dashboard is also bad, since small startups lack the data volume to split test button colors (though big decisions like an $80 versus $200 price are worth testing), and metrics must never replace talking to customers; Airbnb's Brian still hosts guests in his home.

Getting started means picking four or five key metrics, using the simplest analytics available (plain SQL queries or PostHog's SQL tool), and agreeing on written, centralized definitions so marketing and sales stop fighting over what counts as a lead. Definitions must stay consistent; switching from weekly to monthly actives to flatter the numbers only fools yourself. He warns against vanity metrics like page views, GMV, or gross transaction value: a Middle East neobank he advised showed GTV growing 50% every two weeks while revenue stayed flat, because big customers were being bought with massive cashback. Revenue is the right core metric for most B2B companies, and one impressive founder sent ten straight investor updates topped by a big zero, keeping herself honest. Every investor update needs revenue, burn rate (monthly costs minus revenue), and runway: a million dollars in the bank at $100,000 monthly burn means ten months to bankruptcy.

The deep dives cover retention and gross margin. Cohorts whose retention flattens stack into a layer cake of recurring revenue, as at his payments company GoCardless, while cohorts that churn to zero make growth a leaky bucket and a futile endeavor. Net dollar retention nets upsells against churn: ten customers at $10K MRR who lose two but upsell three to $20K end the year at $110K, or 110% NDR. Early B2B SaaS should target 125-150% because initial pricing is too low, features keep shipping, and sales improves; below 100% means fix churn rather than pour money into sales. Gross margin is revenue minus cost of goods sold; AI companies' payments to OpenAI or Anthropic are real COGS even when hidden by free credits, and operational businesses at 5-15% margins need far more revenue than 95%-margin software. Blitzscaling negative-margin businesses, as Uber did with capital as a weapon, left a wasteland of startups; Monzo lost 30-40 pounds per customer before flipping its unit economics and eventually reaching profitability.

## Main ideas
- **Metrics are instruments**: launching without metrics is flying blind, so build basic tracking into the product before launch.
- **Four or five key metrics**: pick a handful, use the simplest analytics solution such as SQL queries or PostHog, and grow the list over time.
- **Agreed, stable definitions**: written centralized definitions prevent internal fights, and changing definitions to flatter numbers only fools yourself.
- **Avoid vanity metrics**: GMV or gross transaction value can grow while revenue stays flat, as with the neobank buying volume through cashback rebates.
- **Revenue, burn rate, runway**: the three numbers that belong at the top of every investor update; hiding them suggests something to hide.
- **Retention layer cake**: cohorts whose retention flattens stack into ever-growing revenue, while churn-to-zero cohorts make a leaky bucket you can never fill.
- **Net dollar retention**: upsells netted against churn should be well above 100% for early B2B SaaS, ideally 125-150%; below 100% means fix the product, not sales.
- **Gross margin matters**: AI model costs are real cost of goods sold even when hidden by free credits, and operational businesses run far below software's 95%.
- **Do not scale negative margins**: the zero-interest-rate blitzscaling era left a wasteland of startups; Monzo fixed its per-customer losses before scaling profitably.
- **Talk to customers anyway**: run the startup on a blend of metrics, customer conversations, and product intuition.

## Mindmap
```mermaid
mindmap
  root((B2B Startup Metrics))
    Why Metrics
      Instruments not flying blind
      Build before launch
      Impresses investors
      Still talk to customers
    Getting Started
      Pick four or five
      Simple SQL analytics
      Agreed written definitions
      Keep definitions consistent
    Core Numbers
      Revenue is key
      Burn rate monthly
      Runway in months
      Avoid vanity metrics
    Retention
      Cohort layer cake
      Leaky bucket churn
      Net dollar retention
      Target above 100 percent
    Gross Margin
      Revenue minus COGS
      AI model costs count
      Free credits hide cost
      Do not scale negative
```
