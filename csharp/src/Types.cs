using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is NaN, infinite or not allowed.</summary>
    InvalidInput = 1,

    /// <summary>An input is outside its limits.</summary>
    OutOfRange = 2,

    /// <summary>A result is not finite.</summary>
    NoValue = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The C library caught a panic.</summary>
    Panic = 5,

    /// <summary>A kind that this binding does not know.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    InvalidStdDev = 7,

    /// <summary>The function does not accept uncertain inputs at this point.</summary>
    UncertainUnsupported = 8,

    /// <summary>An output of an uncertain call is unavailable (a jump at a seam); the reason is in the exception.</summary>
    Unavailable = 9,
}

/// <summary>The IF97 region of a point.</summary>
public enum Region
{
    /// <summary>Liquid water (region 1).</summary>
    Liquid = 1,

    /// <summary>Steam (region 2).</summary>
    Steam = 2,

    /// <summary>Dense fluid near the critical point (region 3).</summary>
    DenseFluid = 3,

    /// <summary>High-temperature steam (region 5).</summary>
    HighTemperatureSteam = 5,
}

/// <summary>A state of water or steam in <c>double</c>: MPa, K, kg/m³, m³/kg, kJ/kg, kJ/(kg K), m/s.</summary>
public readonly record struct State(
    double P, double T, double Rho, double V, double U, double H, double S, double Cp, double Cv, double W);

/// <summary>A state of water or steam in <c>float</c>.</summary>
public readonly record struct StateF32(
    float P, float T, float Rho, float V, float U, float H, float S, float Cp, float Cv, float W);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeState
{
    public double P;
    public double T;
    public double Rho;
    public double V;
    public double U;
    public double H;
    public double S;
    public double Cp;
    public double Cv;
    public double W;

    public readonly State ToState() => new(P, T, Rho, V, U, H, S, Cp, Cv, W);
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeStateF32
{
    public float P;
    public float T;
    public float Rho;
    public float V;
    public float U;
    public float H;
    public float S;
    public float Cp;
    public float Cv;
    public float W;

    public readonly StateF32 ToState() => new(P, T, Rho, V, U, H, S, Cp, Cv, W);
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>The error of a call of the C library.</summary>
public sealed class SteamException : Exception
{
    /// <summary>The detail has an expected value.</summary>
    public const uint HasExpected = 1;

    /// <summary>The detail has a found value.</summary>
    public const uint HasFound = 2;

    /// <summary>The detail has an index.</summary>
    public const uint HasIndex = 4;

    /// <summary>The detail has an expected real value.</summary>
    public const uint HasExpectedValue = 8;

    /// <summary>The detail has a found real value.</summary>
    public const uint HasFoundValue = 16;

    /// <summary>Makes an error from its parts.</summary>
    /// <param name="kind">The kind of the error.</param>
    /// <param name="argumentPosition">The zero-based position of the argument, or -1.</param>
    /// <param name="field">The name of the field, or empty.</param>
    public SteamException(ErrorKind kind, int argumentPosition, string field)
        : this(kind, argumentPosition, field, string.Empty, 0, 0, 0, 0, 0, 0)
    {
    }

    internal SteamException(
        ErrorKind kind, int argumentPosition, string? field, string reason, uint set,
        ulong expected, ulong found, ulong index, double expectedValue, double foundValue)
        : base($"steam error {kind} (argument {argumentPosition}, field '{field}'): {reason}")
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field ?? string.Empty;
        Reason = reason;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument, or -1 when the C library names none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>The bits <see cref="HasExpected"/> and the other Has constants: which fields are set.</summary>
    public uint Set { get; }

    /// <summary>The expected integer, valid when <see cref="HasExpected"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>The found integer, valid when <see cref="HasFound"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>The index, valid when <see cref="HasIndex"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>The expected real value, valid when <see cref="HasExpectedValue"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The found real value, valid when <see cref="HasFoundValue"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the field that failed.</summary>
    public string Field { get; }

    /// <summary>The reason, in words.</summary>
    public string Reason { get; }

    internal static unsafe SteamException FromNative(int code, in NativeDetail detail)
    {
        int raw = code & 0xFF;
        ErrorKind kind = raw is >= 1 and <= 8 ? (ErrorKind)raw : ErrorKind.UnknownError;
        int position = (code >> 8) - 1;
        fixed (NativeDetail* d = &detail)
        {
            string field = Marshal.PtrToStringUTF8((IntPtr)d->Field, 32).Split('\0')[0];
            string reason = Marshal.PtrToStringUTF8((IntPtr)d->Reason, 128).Split('\0')[0];
            return new SteamException(
                kind, position, field, reason, d->Set, d->Expected, d->Found, d->Index, d->ExpectedValue,
                d->FoundValue);
        }
    }
}
