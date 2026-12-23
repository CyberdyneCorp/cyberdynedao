# Files & JSON

## Reading and writing files

The `System.IO.File` helpers cover the common cases in one call — and have
async siblings you should prefer in server code:

```csharp
using System.IO;

string text   = File.ReadAllText("notes.txt");
string[] lines = File.ReadAllLines("notes.txt");
File.WriteAllText("out.txt", "hello");
File.AppendAllText("log.txt", "more\n");

// Async — don't block a thread on disk I/O
string content = await File.ReadAllTextAsync("notes.txt");
await File.WriteAllTextAsync("out.txt", content);
```

For large files, stream instead of loading it all:

```csharp
using StreamReader reader = new("big.log");
string? line;
while ((line = await reader.ReadLineAsync()) is not null)
    Console.WriteLine(line);
```

`Path.Combine` builds paths portably; `Directory` creates/lists folders:

```csharp
string p = Path.Combine("data", "2026", "report.txt");
Directory.CreateDirectory("data/2026");
foreach (var f in Directory.GetFiles("data", "*.txt")) { /* ... */ }
```

## JSON with System.Text.Json

The built-in serializer turns objects to JSON and back:

```csharp
using System.Text.Json;

var person = new Person("Alice", 30);

string json = JsonSerializer.Serialize(person);
Person? back = JsonSerializer.Deserialize<Person>(json);

var opts = new JsonSerializerOptions
{
    WriteIndented = true,
    PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
};
string pretty = JsonSerializer.Serialize(person, opts);
```

Attributes customise the mapping:

```csharp
public class Product
{
    [JsonPropertyName("product_name")] public string Name { get; set; } = "";
    [JsonIgnore] public string InternalId { get; set; } = "";
}
```

Stream straight to/from a file, asynchronously:

```csharp
await using FileStream fs = File.Create("data.json");
await JsonSerializer.SerializeAsync(fs, person);
```

> `System.Text.Json` is the modern, fast, built-in choice (the older
> `Newtonsoft.Json` is still common in legacy code).

**Next:** check your knowledge.
