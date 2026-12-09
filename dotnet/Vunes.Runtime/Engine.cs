using System.Runtime.InteropServices;

namespace Vunes;

/// <summary>
/// Managed facade over the native Vunes engine. The engine owns entity storage
/// and scene serialization; C# owns gameplay code.
/// </summary>
public sealed class Engine : IDisposable
{
    private IntPtr _handle;
    private bool _disposed;

    public Engine()
    {
        _handle = NativeMethods.vunes_engine_create();
        if (_handle == IntPtr.Zero)
        {
            throw new VunesException("failed to create the native Vunes engine");
        }
    }

    public static string Version
        => Marshal.PtrToStringUTF8(NativeMethods.vunes_version()) ?? "unknown";

    public uint EntityCount
    {
        get
        {
            ThrowIfDisposed();
            return NativeMethods.vunes_engine_entity_count(_handle);
        }
    }

    public string? LastError
    {
        get
        {
            ThrowIfDisposed();
            var pointer = NativeMethods.vunes_engine_last_error(_handle);
            return pointer == IntPtr.Zero ? null : Marshal.PtrToStringUTF8(pointer);
        }
    }

    /// <summary>Advances time and returns the number of fixed steps to run.</summary>
    public uint Tick(float deltaSeconds)
    {
        ThrowIfDisposed();
        return NativeMethods.vunes_engine_tick(_handle, deltaSeconds);
    }

    public ulong Spawn(string name)
    {
        ThrowIfDisposed();
        var id = NativeMethods.vunes_engine_spawn(_handle, name);
        if (id == 0)
        {
            throw Failure("spawn entity");
        }

        return id;
    }

    public void Despawn(ulong id)
    {
        ThrowIfDisposed();
        if (NativeMethods.vunes_engine_despawn(_handle, id) == 0)
        {
            throw Failure($"despawn entity {id}");
        }
    }

    public void SetTransform(ulong id, Transform2D transform)
    {
        ThrowIfDisposed();
        var result = NativeMethods.vunes_engine_set_transform(
            _handle,
            id,
            transform.Position.X,
            transform.Position.Y,
            transform.Rotation,
            transform.Scale.X,
            transform.Scale.Y);
        if (result == 0)
        {
            throw Failure($"set transform for entity {id}");
        }
    }

    public Transform2D GetTransform(ulong id)
    {
        ThrowIfDisposed();
        var values = new float[5];
        if (NativeMethods.vunes_engine_get_transform(_handle, id, values) == 0)
        {
            throw Failure($"get transform for entity {id}");
        }

        return new Transform2D(
            new Vector2(values[0], values[1]),
            values[2],
            new Vector2(values[3], values[4]));
    }

    public void SetSprite(ulong id, Sprite sprite)
    {
        ThrowIfDisposed();
        var result = NativeMethods.vunes_engine_set_sprite(
            _handle,
            id,
            sprite.Texture,
            sprite.Size.X,
            sprite.Size.Y,
            sprite.Layer,
            sprite.Color.R,
            sprite.Color.G,
            sprite.Color.B,
            sprite.Color.A,
            sprite.Visible ? 1 : 0);
        if (result == 0)
        {
            throw Failure($"set sprite for entity {id}");
        }
    }

    public void ClearSprite(ulong id)
    {
        ThrowIfDisposed();
        if (NativeMethods.vunes_engine_clear_sprite(_handle, id) == 0)
        {
            throw Failure($"clear sprite for entity {id}");
        }
    }

    public void LoadScene(string json)
    {
        ThrowIfDisposed();
        if (NativeMethods.vunes_engine_load_scene_json(_handle, json) == 0)
        {
            throw Failure("load scene");
        }
    }

    public string SaveScene(string name)
    {
        ThrowIfDisposed();
        var pointer = NativeMethods.vunes_engine_scene_json(_handle, name);
        if (pointer == IntPtr.Zero)
        {
            throw Failure("save scene");
        }

        try
        {
            return Marshal.PtrToStringUTF8(pointer) ?? string.Empty;
        }
        finally
        {
            NativeMethods.vunes_string_free(pointer);
        }
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        if (_handle != IntPtr.Zero)
        {
            NativeMethods.vunes_engine_destroy(_handle);
            _handle = IntPtr.Zero;
        }

        GC.SuppressFinalize(this);
    }

    ~Engine() => Dispose();

    private VunesException Failure(string operation)
    {
        var error = LastError;
        return new VunesException(error is null ? $"{operation} failed" : $"{operation} failed: {error}");
    }

    private void ThrowIfDisposed()
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
    }
}
