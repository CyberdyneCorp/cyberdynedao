# Databases & ORMs in web apps

Behind almost every web app is a **database** holding the durable state — users,
posts, orders. The backend reads and writes it on each request. (The Databases
track goes deep; here's the web-developer's view.)

**SQL vs NoSQL** in brief: **relational** databases (PostgreSQL, MySQL) store
**tables** with a fixed schema and give you **joins** and **ACID transactions** —
the right default for most apps with related data and correctness needs.
**NoSQL** (MongoDB, DynamoDB, Redis) trades joins/strong schema for flexibility,
scale, or speed — pick it for specific access patterns, caching, or huge scale.

Most code talks to the database through an **ORM** (Object-Relational Mapper) —
SQLAlchemy, Prisma, ActiveRecord — which maps **tables to objects/classes** so you
write application code instead of raw SQL:

```js
// ORM-style (pseudocode)
const user = await User.create({ email, name });
const courses = await Course.where({ published: true }).limit(10);
```

ORMs give productivity, safety, and portability — but mind the famous traps:

- **The N+1 query problem** — looping over N records and lazily loading a relation
  fires **1 + N** queries (one per item) instead of **one** join. The classic web
  performance killer; fix with **eager loading**.
- **SQL injection** — never build queries by string-concatenating user input. Use
  **parameterised queries / the ORM's binding** (`WHERE id = $1`), which the ORM
  does for you (Security track).
- **Migrations** — schema changes are version-controlled, ordered scripts
  (`add column`, `create index`) applied consistently across environments — never
  edit a production schema by hand.

Two web-relevant performance levers: **indexes** (a missing index turns a fast
lookup into a full-table scan — the first thing to check when a query is slow) and
a **cache** in front of hot reads (Redis), as in the System Design track. The
data layer is where correctness (transactions), security (parameterisation), and
performance (indexes, N+1, caching) all meet — handle it with care.
