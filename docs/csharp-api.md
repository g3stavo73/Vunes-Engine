# C# API

Namespace: `Vunes`. Assembly: `Vunes.Runtime` (net8.0).

## Engine

| Member | Description |
| --- | --- |
| `Engine()` | Creates a native engine with a 60 Hz fixed step. Throws `VunesException` if the native library cannot be loaded. |
| `static string Version` | Engine version reported by the native core. |
| `uint Tick(float deltaSeconds)` | Advances time and returns the number of fixed steps to run. |
| `uint EntityCount` | Number of live entities. |
| `ulong Spawn(string name)` | Creates an entity and returns its stable id. |
| `void Despawn(ulong id)` | Removes an entity. |
| `void SetTransform(ulong id, Transform2D)` / `Transform2D GetTransform(ulong id)` | Reads or writes position, rotation and scale. |
| `void SetSprite(ulong id, Sprite)` / `void ClearSprite(ulong id)` | Attaches or removes a sprite component. |
| `void LoadScene(string json)` / `string SaveScene(string name)` | Validates and loads a scene, or serializes the current world. |
| `string? LastError` | Last native error message, if any. |
| `Dispose()` | Frees the native engine. Use `using`. |

All members throw `VunesException` when the native call fails and
`ObjectDisposedException` after disposal.

## Value types

```csharp
public readonly record struct Vector2(float X, float Y);
public readonly record struct Transform2D(Vector2 Position, float Rotation, Vector2 Scale);
public readonly record struct Color(float R, float G, float B, float A);
public readonly record struct Sprite(string Texture, Vector2 Size, int Layer, Color Color, bool Visible);
```

Helpers: `Transform2D.At(x, y)`, `Transform2D.Identity`, `Sprite.Create(...)`.

## Example loop

```csharp
using Vunes;

using var engine = new Engine();
var player = engine.Spawn("Player");
engine.SetTransform(player, Transform2D.At(64f, 64f));
engine.SetSprite(player, Sprite.Create("player.png", 32f, 32f, layer: 1));

var last = DateTime.UtcNow;
while (true)
{
    var now = DateTime.UtcNow;
    var dt = (float)(now - last).TotalSeconds;
    last = now;

    var steps = engine.Tick(dt);
    for (var step = 0; step < steps; step++)
    {
        // Fixed-step gameplay update goes here.
    }

    // Rendering is still native-side in v0.1; see docs/roadmap.md.
}
```

## Threading

The engine handle is not thread-safe. Create, tick, mutate and dispose it from a
single thread. The MCP server is a separate process and does not share state.
