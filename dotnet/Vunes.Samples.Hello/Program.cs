using Vunes;

using var engine = new Engine();
Console.WriteLine($"Vunes {Engine.Version}");

var player = engine.Spawn("Player");
engine.SetTransform(player, new Transform2D(new Vector2(10f, 20f), 0f, Vector2.One));
engine.SetSprite(player, Sprite.Create("player.png", 32f, 32f, layer: 1));

var enemy = engine.Spawn("Enemy");
engine.SetTransform(enemy, Transform2D.At(64f, 32f));

for (var frame = 0; frame < 60; frame++)
{
    engine.Tick(1f / 60f);
}

Console.WriteLine($"entities: {engine.EntityCount}");
Console.WriteLine(engine.SaveScene("main"));
