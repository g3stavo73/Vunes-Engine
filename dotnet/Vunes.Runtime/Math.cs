namespace Vunes;

public readonly record struct Vector2(float X, float Y)
{
    public static readonly Vector2 Zero = new(0f, 0f);
    public static readonly Vector2 One = new(1f, 1f);
}

public readonly record struct Color(float R, float G, float B, float A)
{
    public static readonly Color White = new(1f, 1f, 1f, 1f);
    public static readonly Color Black = new(0f, 0f, 0f, 1f);

    public static Color Rgba(float r, float g, float b, float a) => new(r, g, b, a);
}

public readonly record struct Transform2D(Vector2 Position, float Rotation, Vector2 Scale)
{
    public static readonly Transform2D Identity = new(Vector2.Zero, 0f, Vector2.One);

    public static Transform2D At(float x, float y) => new(new Vector2(x, y), 0f, Vector2.One);
}

public readonly record struct Sprite(
    string Texture,
    Vector2 Size,
    int Layer,
    Color Color,
    bool Visible)
{
    public static Sprite Create(string texture, float width, float height, int layer = 0)
        => new(texture, new Vector2(width, height), layer, Color.White, true);
}
