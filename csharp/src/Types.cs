using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.GraphInvariants;

[InlineArray(32)]
internal struct U32x32 { private uint e0; }

[InlineArray(32)]
internal struct Bytes32 { private byte e0; }

[InlineArray(128)]
internal struct Bytes128 { private byte e0; }

[InlineArray(33)]
internal struct I128x33 { private NI128 e0; }

[InlineArray(625)]
internal struct U64x625 { private ulong e0; }

[StructLayout(LayoutKind.Sequential)]
internal struct NGraph { public uint n; public U32x32 adjacency; }

[StructLayout(LayoutKind.Sequential)]
internal struct NI128 { public ulong lo; public long hi; }

[StructLayout(LayoutKind.Sequential)]
internal struct NU128 { public ulong lo; public ulong hi; }

[StructLayout(LayoutKind.Sequential)]
internal struct NPoly { public uint degree; public I128x33 coefficients; }

[StructLayout(LayoutKind.Sequential)]
internal struct NTutte { public uint x_degree; public uint y_degree; public U64x625 coefficients; }

[StructLayout(LayoutKind.Sequential)]
internal struct NDetail
{
    public int code;
    public uint set;
    public ulong expected;
    public ulong found;
    public ulong index;
    public double expected_value;
    public double found_value;
    public Bytes32 field;
    public Bytes128 reason;
}

/// <summary>A simple undirected graph of at most 32 vertices. Adjacency[i] is the bit set of the neighbours of vertex i.</summary>
public readonly record struct Graph(uint N, uint[] Adjacency)
{
    /// <summary>The largest graph order.</summary>
    public const int MaxVertices = 32;

    /// <summary>Returns true when vertices u and v are joined.</summary>
    public bool HasEdge(int u, int v) =>
        Adjacency is not null && u >= 0 && u < Adjacency.Length && v >= 0 && v < 32 && ((Adjacency[u] >> v) & 1) != 0;

    internal NGraph ToNative()
    {
        NGraph g = default;
        if (Adjacency is null) { return g; }
        g.n = N;
        for (int i = 0; i < Math.Min(Adjacency.Length, MaxVertices); i++) { g.adjacency[i] = Adjacency[i]; }
        return g;
    }

    internal static Graph FromNative(in NGraph g)
    {
        var a = new uint[MaxVertices];
        for (int i = 0; i < MaxVertices; i++) { a[i] = g.adjacency[i]; }
        return new Graph(g.n, a);
    }
}

/// <summary>An integer polynomial. Coefficients[i] is the coefficient of x to the power i.</summary>
public readonly record struct Poly(Int128[] Coefficients)
{
    internal static Poly FromNative(in NPoly p)
    {
        var c = new Int128[(int)p.degree + 1];
        for (int i = 0; i < c.Length; i++) { c[i] = new Int128((ulong)p.coefficients[i].hi, p.coefficients[i].lo); }
        return new Poly(c);
    }
}

/// <summary>A Tutte polynomial. Coefficient(i, j) is the coefficient of x^i y^j.</summary>
public readonly record struct Tutte(uint XDegree, uint YDegree, ulong[] Coefficients)
{
    /// <summary>The coefficient of x to the power i and y to the power j.</summary>
    public ulong Coefficient(int i, int j) => Coefficients[(i * 25) + j];

    internal static Tutte FromNative(in NTutte t)
    {
        var c = new ulong[625];
        for (int i = 0; i < 625; i++) { c[i] = t.coefficients[i]; }
        return new Tutte(t.x_degree, t.y_degree, c);
    }
}

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    InvalidInput = 1,
    NoValue = 2,
    NullPointer = 3,
    Panic = 4,
    UnknownError = 5,
}

/// <summary>An error of the library, with the fields of the C error detail.</summary>
public sealed class RiceMathException : Exception
{
    public RiceMathException(ErrorKind kind, string message) : base(message) { Kind = kind; }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument at fault, or null.</summary>
    public int? ArgumentPosition { get; init; }

    /// <summary>The name of the input at fault.</summary>
    public string Field { get; init; } = string.Empty;

    /// <summary>The reason text of the C library.</summary>
    public string Reason { get; init; } = string.Empty;

    public ulong? Expected { get; init; }
    public ulong? Found { get; init; }
    public ulong? Index { get; init; }
    public double? ExpectedValue { get; init; }
    public double? FoundValue { get; init; }

    internal static RiceMathException Argument(string field, string reason) =>
        new(ErrorKind.InvalidInput, $"InvalidInput: {field}: {reason}") { Field = field, Reason = reason };

    private static string Text(ReadOnlySpan<byte> b)
    {
        int n = b.IndexOf((byte)0);
        return System.Text.Encoding.UTF8.GetString(n < 0 ? b : b[..n]);
    }

    internal static RiceMathException FromStatus(int status, in NDetail d)
    {
        int k = status & 0xff;
        ErrorKind kind = Enum.IsDefined(typeof(ErrorKind), k) ? (ErrorKind)k : ErrorKind.UnknownError;
        int pos = (status >> 8) - 1;
        NDetail copy = d;
        string field = Text(MemoryMarshal.CreateReadOnlySpan(ref copy.field[0], 32));
        string reason = Text(MemoryMarshal.CreateReadOnlySpan(ref copy.reason[0], 128));
        string msg = kind + (field.Length > 0 ? ": " + field : string.Empty) + (reason.Length > 0 ? ": " + reason : string.Empty);
        return new RiceMathException(kind, msg)
        {
            ArgumentPosition = pos >= 0 ? pos : null,
            Field = field,
            Reason = reason,
            Expected = (d.set & 1) != 0 ? d.expected : null,
            Found = (d.set & 2) != 0 ? d.found : null,
            Index = (d.set & 4) != 0 ? d.index : null,
            ExpectedValue = (d.set & 8) != 0 ? d.expected_value : null,
            FoundValue = (d.set & 16) != 0 ? d.found_value : null,
        };
    }
}
