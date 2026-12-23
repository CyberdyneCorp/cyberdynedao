# CRUD & query operators

Using the `mongosh` shell (JavaScript):

```javascript
// Create
db.users.insertOne({ name: "Ada", age: 36, city: "London" });
db.users.insertMany([{ name: "Bob" }, { name: "Cara" }]);

// Read
db.users.find({ city: "London" });
db.users.findOne({ name: "Ada" });

// Update
db.users.updateOne({ name: "Ada" }, { $set: { age: 37 } });

// Delete
db.users.deleteOne({ name: "Bob" });
```

## Query operators

Filters use `$`-prefixed operators:

```javascript
db.users.find({ age: { $gt: 30 } });             // greater than
db.users.find({ city: { $in: ["London", "Berlin"] } });
db.users.find({ age: { $gte: 18, $lt: 65 } });   // combine
db.users.find({ "address.city": "London" });     // nested field
```

`$gt/$gte/$lt/$lte`, `$in`, `$ne`, `$exists`, `$and/$or` cover most queries.

**Next:** aggregation and indexes.
