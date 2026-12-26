using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>Finds the C library: the file in RICEMATH_STEAM_LIB, then the library of the package, then the system.</summary>
internal static class Loader
{
    internal const string LibraryName = "ricemath_steam_capi";
    internal const string Variable = "RICEMATH_STEAM_LIB";

    private static readonly object Gate = new();
    private static bool registered;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_steam_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_steam_capi.dylib"
        : "libricemath_steam_capi.so";

    internal static void Ensure()
    {
        lock (Gate)
        {
            if (registered)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
            registered = true;
        }
    }

    internal static IntPtr Open() => Resolve(LibraryName, typeof(Loader).Assembly, null);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file) && NativeLibrary.TryLoad(file, out IntPtr handle))
        {
            return handle;
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string packed = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packed) && NativeLibrary.TryLoad(packed, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            $"The C library was not found. Set the environment variable {Variable} to the file {FileName}, "
            + "or put that file on the system library path.");
    }
}
