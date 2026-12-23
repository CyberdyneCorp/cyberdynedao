# What is C# and .NET?

**C#** is a modern, statically-typed, object-oriented language from Microsoft.
**.NET** is the platform it runs on: your code compiles to an intermediate
language (IL) that the **Common Language Runtime (CLR)** just-in-time compiles
and runs — with a garbage collector managing memory for you.

```mermaid
flowchart LR
  S[Program.cs] --> C[C# compiler] --> IL[IL + metadata in a .dll]
  IL --> JIT[CLR / JIT] --> N[native code runs]
```

It's cross-platform (Windows, Linux, macOS) and powers console tools, web APIs
(ASP.NET Core), desktop, mobile (MAUI), games (Unity) and cloud services.

## The dotnet CLI

Everything starts from the `dotnet` command:

```bash
dotnet --version            # check the installed SDK
dotnet new console -n MyApp # scaffold a console app
cd MyApp
dotnet run                  # build and run
dotnet build                # compile only
dotnet publish -c Release   # produce a deployable build
```

## Hello, World — then and now

Older C# wrapped everything in a namespace and a `Main` method:

```csharp
using System;
namespace HelloWorld
{
    class Program
    {
        static void Main(string[] args)
        {
            Console.WriteLine("Hello, World!");
        }
    }
}
```

Modern C# (9+) lets a file *be* the program with **top-level statements** — the
compiler generates the boilerplate:

```csharp
Console.WriteLine("Hello, World!");
```

That single line is a complete program. The rest of this course builds on it.

**Next:** the values you store — variables and types.
