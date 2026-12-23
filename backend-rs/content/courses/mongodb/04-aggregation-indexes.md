# Aggregation & indexes

## The aggregation pipeline

Documents flow through **stages**, each transforming the stream — like Unix
pipes. It's how you do grouping and analytics:

```javascript
db.orders.aggregate([
  { $match: { status: "paid" } },                 // filter
  { $group: { _id: "$userId", total: { $sum: "$amount" } } },  // group + sum
  { $sort: { total: -1 } },                       // sort desc
  { $limit: 10 }
]);
```

Common stages: `$match`, `$group`, `$sort`, `$project` (reshape), `$lookup`
(join another collection).

## Indexes

Like SQL, indexes make queries fast:

```javascript
db.users.createIndex({ city: 1 });        // 1 = ascending
db.users.createIndex({ email: 1 }, { unique: true });
```

Without an index, a query scans every document; with one, MongoDB jumps
straight to matches. Index the fields you filter and sort on.

**Next:** test what you've learned.
