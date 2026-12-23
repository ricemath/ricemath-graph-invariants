using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.GraphInvariants;

internal static class Loader
{
    internal const string Variable = "RICEMATH_GRAPH_INVARIANTS_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_graph_invariants_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_graph_invariants_capi.dylib" :
        "libricemath_graph_invariants_capi.so";

    [ModuleInitializer]
    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib) { return IntPtr.Zero; }
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out IntPtr h)) { return h; }
        string rid = RuntimeInformation.RuntimeIdentifier;
        string[] candidates =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName),
            Path.Combine(Path.GetDirectoryName(assembly.Location) ?? string.Empty, "runtimes", rid, "native", FileName),
        };
        foreach (string c in candidates)
        {
            if (File.Exists(c) && NativeLibrary.TryLoad(c, out h)) { return h; }
        }
        if (NativeLibrary.TryLoad(name, assembly, path, out h)) { return h; }
        throw new DllNotFoundException($"The RiceMath C library was not found. Set the environment variable {Variable} to the full path of the file {FileName}.");
    }
}
