using Vunes;
using Xunit;

namespace Vunes.Tests;

public sealed class EngineTests
{
    [Fact]
    public void Engine_reports_version()
    {
        Assert.False(string.IsNullOrWhiteSpace(Engine.Version));
    }

    [Fact]
    public void Spawn_and_transform_round_trip()
    {
        using var engine = new Engine();
        var id = engine.Spawn("Player");
        Assert.Equal(1u, engine.EntityCount);

        engine.SetTransform(id, new Transform2D(new Vector2(3f, 4f), 0.5f, new Vector2(2f, 2f)));
        var transform = engine.GetTransform(id);
        Assert.Equal(3f, transform.Position.X);
        Assert.Equal(4f, transform.Position.Y);
        Assert.Equal(0.5f, transform.Rotation);
        Assert.Equal(2f, transform.Scale.X);
    }

    [Fact]
    public void Scene_json_round_trips()
    {
        using var source = new Engine();
        var id = source.Spawn("Hero");
        source.SetTransform(id, Transform2D.At(8f, 9f));
        source.SetSprite(id, Sprite.Create("hero.png", 16f, 16f, 3));
        var json = source.SaveScene("main");
        Assert.Contains("Hero", json);

        using var target = new Engine();
        target.LoadScene(json);
        Assert.Equal(1u, target.EntityCount);
        Assert.Equal(8f, target.GetTransform(id).Position.X);
    }

    [Fact]
    public void Despawn_removes_entity()
    {
        using var engine = new Engine();
        var id = engine.Spawn("Temp");
        engine.Despawn(id);
        Assert.Equal(0u, engine.EntityCount);
        Assert.Throws<VunesException>(() => engine.GetTransform(id));
    }

    [Fact]
    public void Invalid_scene_throws_with_native_message()
    {
        using var engine = new Engine();
        var error = Assert.Throws<VunesException>(() => engine.LoadScene("{\"format\":\"wrong\",\"name\":\"main\",\"entities\":[]}"));
        Assert.Contains("format", error.Message, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public void Disposed_engine_rejects_calls()
    {
        var engine = new Engine();
        engine.Dispose();
        Assert.Throws<ObjectDisposedException>(() => engine.Tick(0.016f));
    }
}
