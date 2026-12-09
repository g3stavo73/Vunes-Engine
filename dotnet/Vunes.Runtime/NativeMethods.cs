using System.Reflection;
using System.Runtime.InteropServices;

namespace Vunes;

internal static class NativeMethods
{
    private const string Library = "vunes_ffi";

    static NativeMethods()
    {
        NativeLibrary.SetDllImportResolver(typeof(NativeMethods).Assembly, Resolve);
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        foreach (var candidate in Candidates())
        {
            if (File.Exists(candidate))
            {
                return NativeLibrary.Load(candidate);
            }
        }

        return IntPtr.Zero;
    }

    private static IEnumerable<string> Candidates()
    {
        var overridePath = Environment.GetEnvironmentVariable("VUNES_NATIVE_LIB");
        if (!string.IsNullOrWhiteSpace(overridePath))
        {
            yield return overridePath;
        }

        var names = new[]
        {
            "libvunes_ffi.so",
            "libvunes_ffi.dylib",
            "vunes_ffi.dll",
        };

        foreach (var name in names)
        {
            yield return Path.Combine(AppContext.BaseDirectory, name);
        }

        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            foreach (var name in names)
            {
                yield return Path.Combine(directory.FullName, "target", "debug", name);
                yield return Path.Combine(directory.FullName, "target", "release", name);
            }

            directory = directory.Parent;
        }
    }

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr vunes_version();

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr vunes_engine_create();

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr vunes_engine_create_with_fixed_step(float step);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern void vunes_engine_destroy(IntPtr handle);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern uint vunes_engine_tick(IntPtr handle, float delta);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern uint vunes_engine_entity_count(IntPtr handle);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern ulong vunes_engine_spawn(IntPtr handle, [MarshalAs(UnmanagedType.LPUTF8Str)] string name);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_despawn(IntPtr handle, ulong id);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_set_transform(
        IntPtr handle, ulong id, float x, float y, float rotation, float scaleX, float scaleY);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_get_transform(
        IntPtr handle, ulong id, [Out, MarshalAs(UnmanagedType.LPArray, SizeConst = 5)] float[] values);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_set_sprite(
        IntPtr handle, ulong id, [MarshalAs(UnmanagedType.LPUTF8Str)] string texture,
        float width, float height, int layer, float r, float g, float b, float a, int visible);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_clear_sprite(IntPtr handle, ulong id);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern int vunes_engine_load_scene_json(
        IntPtr handle, [MarshalAs(UnmanagedType.LPUTF8Str)] string json);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr vunes_engine_scene_json(
        IntPtr handle, [MarshalAs(UnmanagedType.LPUTF8Str)] string name);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern void vunes_string_free(IntPtr value);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr vunes_engine_last_error(IntPtr handle);
}
