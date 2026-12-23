# Tips For Technical Startup Founders

## Summary
Diana, a YC group partner and former CTO of an augmented reality SDK startup that sold to Niantic, distills advice from many YC technical founders for each early stage. A technical founder is not somebody hired to build the app but a partner committed to the company's success: leading product building, talking to users, doing all the tech things from front end to devops and even IT, and favoring good-enough architecture, bias to action, and comfort with technical debt over big-company perfectionism.

In the ideating stage the goal is a prototype in a matter of days, built on prototyping tools: clickable Figma mockups for software, an afternoon terminal script for devtools, or 3D renderings for hardware, as with Remora's truck-mounted carbon capture. Optimizely, after abandoning a Twitter referral widget, built a visual A/B-testing prototype as a JavaScript file on S3 that only the founders could operate, yet it thrilled marketers. Mistakes here are overbuilding toward a full MVP, not showing users soon enough, and clinging to bad ideas. In the MVP stage the goal is launching in weeks and getting commitment, ideally payment. Hiring now usually backfires: finding someone good takes over a month, and outsourcing the build costs founders key product insights; Justin.tv's four founders built everything themselves before later hiring overlooked misfit engineers. Her principles: do things that don't scale, like Stripe's founders manually filling bank forms for every payment; build a 90/10 solution (Paul Buchheit's term) by restricting dimensions, the way DoorDash launched as Palo Alto Delivery with PDF menus, a founder's phone number, Google Forms as the back end, and Find My Friends for driver tracking, its Palo Alto focus nailing suburban unit economics before scaling; and choose the tech stack for iteration speed, leaning on third-party tools like Auth0, Stripe, React Native, and Firebase. Facebook scaled PHP later with the HipHop transpiler, and WayUp's self-taught CTO chose Django over the then far more popular Rails. The only tech choices that matter are those tied to customer promises.

After launch, iterate toward product-market fit by marrying hard data from simple analytics (Google Analytics, Amplitude, Mixpanel) with soft data from user conversations: WePay pivoted from a Venmo-like consumer product to a payments API after learning GoFundMe only wanted the payments. Continuously launch, as Segment did with five launches in about a month after pivoting from classroom analytics, and tolerate tech debt: Pokemon Go's launch login failures at Twitter-scale load did not kill a game that still earns over a billion dollars a year. Post product-market fit, the role shifts to refactoring, hiring, and engineering culture, with coding time shrinking from about 70% on a small team toward none beyond ten engineers.

## Main ideas
- **A partner, not just a dev**: the technical founder leads building and user conversations, does every tech job, and commits to whatever it takes.
- **Prototype in days**: use clickable Figma mockups, quick scripts, or 3D renderings purely to show and demo to users, as Optimizely and Remora did.
- **Do not overbuild**: thinking you need a full MVP at the ideating stage and clinging to bad ideas are the classic prototype mistakes.
- **Delay hiring**: early hires slow the launch and cost founders key product insights; Justin.tv's founders built the MVP entirely themselves.
- **Do things that don't scale**: Stripe's founders manually processed payments and filled bank forms so they could launch sooner.
- **Build 90/10 solutions**: restrict the problem's dimensions like DoorDash's static-page, Google-Forms Palo Alto launch assembled in one afternoon.
- **Choose tech for iteration speed**: pick what you are dangerous enough with and lean on third-party tools like Auth0, Stripe, and Firebase; Facebook fixed PHP scaling later.
- **Iterate with hard and soft data**: marry simple analytics with continual user conversations, as WePay did when pivoting to a payments API for GoFundMe.
- **Continuously launch and tolerate tech debt**: Segment launched five times in a month, and Pokemon Go's broken launch did not kill it.
- **The role evolves after PMF**: refactor, hire, and shape engineering culture as founder coding time shrinks from 70% toward zero.

## Mindmap
```mermaid
mindmap
  root((Technical Founder Tips))
    Founder Role
      Partner not just dev
      Do all tech things
      Talk to users
      Good enough beats perfect
    Ideating Stage
      Prototype in days
      Clickable Figma demos
      Renderings for hardware
      Do not overbuild
    MVP Stage
      Launch in weeks
      Things that do not scale
      90 10 solutions
      Avoid early hiring
    Tech Stack
      Choose for iteration speed
      Use third party tools
      Choices tied to promises
    After Launch
      Hard and soft data
      Continuously launch
      Tech debt is fine
      Balance building and fixing
    After PMF
      Refactor and scale
      Hire and delegate
      Coding time shrinks
```
