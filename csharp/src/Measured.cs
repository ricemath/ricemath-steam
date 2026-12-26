using System.Collections.Concurrent;
using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input. For a temperature it is a difference.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: the standard deviation is 0.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number with standard deviation 0.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    /// <param name="position">The zero-based position of the input.</param>
    /// <param name="name">The name of the input.</param>
    public void Check(int position = -1, string name = "input")
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new SteamException(
                ErrorKind.InvalidStdDev, position, "std_dev",
                $"std_dev of {name} is {StdDev.ToString(CultureInfo.InvariantCulture)}: it must be finite and not negative",
                0, 0, 0, 0, 0, 0);
        }
    }
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;

    internal MeasuredResult(double value, double stdDev, double[] gradient, string[] warnings)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
    }

    internal MeasuredResult(string reason, string[] warnings)
    {
        value = double.NaN;
        stdDev = double.NaN;
        Gradient = [];
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>False when this output is unavailable (a jump at a seam).</summary>
    public bool IsAvailable => Reason == null;

    /// <summary>The reason that this output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>The value; the same bits as the plain call. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>The standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>The partial derivatives of this output, one for each input in the order of the plain function.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>The warnings, for example near_limit. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Shows value, standard deviation and each warning.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string text = IsAvailable
            ? FormattableString.Invariant($"{value:R} +/- {stdDev:R}")
            : "unavailable: " + Reason;
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private SteamException Unavailable() =>
        new(ErrorKind.Unavailable, -1, string.Empty, Reason ?? string.Empty, 0, 0, 0, 0, 0, 0);
}

/// <summary>A state of water or steam where each field is a <see cref="MeasuredResult"/>.</summary>
public sealed record StateMeasured(
    MeasuredResult P, MeasuredResult T, MeasuredResult Rho, MeasuredResult V, MeasuredResult U,
    MeasuredResult H, MeasuredResult S, MeasuredResult Cp, MeasuredResult Cv, MeasuredResult W)
{
    /// <summary>The ten fields in the order of the plain <see cref="State"/>.</summary>
    /// <returns>The fields.</returns>
    public MeasuredResult[] ToArray() => [P, T, Rho, V, U, H, S, Cp, Cv, W];

    /// <summary>Shows each field.</summary>
    /// <returns>The text.</returns>
    public override string ToString() =>
        $"p={P}, t={T}, rho={Rho}, v={V}, u={U}, h={H}, s={S}, cp={Cp}, cv={Cv}, w={W}";
}

internal static unsafe class UncertainCore
{
    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();

    private static IntPtr Export(string name) => Exports.GetOrAdd(name, n =>
    {
        Loader.Ensure();
        IntPtr handle = NativeLibrary.Load(Loader.LibraryName, typeof(Loader).Assembly, null);
        return NativeLibrary.GetExport(handle, n);
    });

    private static string NoteText(int note)
    {
        var text = (delegate* unmanaged<int, byte*>)Export("rm_steam_note_text");
        return Marshal.PtrToStringUTF8((IntPtr)text(note)) ?? string.Empty;
    }

    internal static MeasuredResult[] Run(
        string entry, string[] names, int outputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev,
        ReadOnlySpan<double> correlation)
    {
        int n = names.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException($"{entry}: expected {n} values and {n} standard deviations");
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new ArgumentException($"{entry}: the correlation matrix must be empty or {n}*{n} (row-major)");
        }

        for (int i = 0; i < n; i++)
        {
            new Measured(value[i], stdDev[i]).Check(i, names[i]);
        }

        var call = (delegate* unmanaged<double*, double*, double*, double*, double*, int*, double*, NativeDetail*, int>)
            Export("rm_steam_" + entry + "_propagate");
        double[] outValue = new double[outputs];
        double[] outStd = new double[outputs];
        int[] outNote = new int[outputs];
        double[] outGrad = new double[outputs * n];
        NativeDetail detail = default;
        int code;
        fixed (double* v = value, s = stdDev, c = correlation, ov = outValue, os = outStd, og = outGrad)
        fixed (int* on = outNote)
        {
            code = call(v, s, c, ov, os, on, og, &detail);
        }

        if (code != 0)
        {
            throw SteamException.FromNative(code, in detail);
        }

        MeasuredResult[] result = new MeasuredResult[outputs];
        for (int k = 0; k < outputs; k++)
        {
            string[] warnings = Warn(outNote[k], names);
            result[k] = (outNote[k] & 0xFF) == 2
                ? new MeasuredResult(NoteText(outNote[k]), warnings)
                : new MeasuredResult(outValue[k], outStd[k], outGrad[(k * n)..((k + 1) * n)], warnings);
        }

        return result;
    }

    private static string[] Warn(int note, string[] names)
    {
        int kind = note & 0xFF;
        if (note == 0 || kind != 1)
        {
            return [];
        }

        int position = (note >> 8) - 1;
        return position >= 0 && position < names.Length
            ? [$"near_limit: input '{names[position]}' is within 2 standard deviations of a limit"]
            : [NoteText(note)];
    }

    internal static StateMeasured State(
        string entry, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev,
        ReadOnlySpan<double> correlation)
    {
        MeasuredResult[] r = Run(entry, names, 10, value, stdDev, correlation);
        return new StateMeasured(r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9]);
    }
}
