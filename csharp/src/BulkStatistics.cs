using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>Count, failed rows, mean, deviation, smallest and largest value of one set of rows.</summary>
/// <param name="Count">The rows with a value.</param>
/// <param name="Failed">The rows that failed.</param>
/// <param name="Mean">The mean, or NaN when no row has a value.</param>
/// <param name="Variance">The sample variance, or NaN with fewer than two values.</param>
/// <param name="StdDev">The standard deviation, or NaN with fewer than two values.</param>
/// <param name="Min">The row and the value of the smallest result, or null.</param>
/// <param name="Max">The row and the value of the largest result, or null.</param>
public sealed record Summary(
    ulong Count,
    ulong Failed,
    double Mean,
    double Variance,
    double StdDev,
    (ulong Row, double Value)? Min,
    (ulong Row, double Value)? Max);

/// <summary>The counts for one limit.</summary>
/// <param name="Limit">The limit.</param>
/// <param name="Below">The rows below the limit.</param>
/// <param name="AtOrAbove">The rows at or above the limit.</param>
public sealed record LimitCount(double Limit, ulong Below, ulong AtOrAbove);

/// <summary>The histogram of a call.</summary>
/// <param name="Low">The low edge.</param>
/// <param name="High">The high edge.</param>
/// <param name="Counts">The count of each bin.</param>
/// <param name="Below">The rows below the low edge.</param>
/// <param name="Above">The rows at or above the high edge.</param>
public sealed record Histogram(double Low, double High, ulong[] Counts, ulong Below, ulong Above);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct CSummary
{
    public nuint Size;
    public ulong Count;
    public ulong Failed;
    public double Mean;
    public double Variance;
    public double StdDev;
    public int HasMin;
    public int HasMax;
    public ulong MinRow;
    public double Min;
    public ulong MaxRow;
    public double Max;
    public fixed ulong State[12];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct CStats
{
    public nuint Size;
    public nuint Column;
    public ulong FirstRow;
    public CSummary Summary;
    public nuint NLimits;
    public double* Limits;
    public ulong* Below;
    public ulong* AtOrAbove;
    public nuint Bins;
    public double Low;
    public double High;
    public ulong* BinCounts;
    public ulong HistBelow;
    public ulong HistAbove;
    public nuint NGroups;
    public uint* GroupIds;
    public nuint NGroupIds;
    public CSummary* Groups;
}

/// <summary>The statistics parameters of a bulk call.</summary>
internal sealed record StatisticsRequest(
    bool Summary = false,
    double[]? Limits = null,
    (double Low, double High, int Bins)? Histogram = null,
    int[]? Groups = null,
    bool Values = true,
    int Column = 0,
    long FirstRow = 0)
{
    public bool Wanted => Summary || Limits != null || Histogram != null || Groups != null || !Values;
}

/// <summary>
/// The statistics of one bulk call, with named fields and <see cref="Merge"/>. The library calculates them
/// inside the call; nothing is calculated in C#.
/// </summary>
public sealed unsafe class Statistics
{
    private readonly CSummary total;
    private readonly CSummary[] groupRaw;
    private readonly nuint column;
    private readonly ulong firstRow;
    private readonly double low;
    private readonly double high;
    private readonly ulong histBelow;
    private readonly ulong histAbove;
    private readonly double[] limitValues;
    private readonly ulong[] below;
    private readonly ulong[] atOrAbove;
    private readonly ulong[] counts;
    private readonly bool hasHistogram;

    internal Statistics(CStats raw, double[] limits, ulong[] below, ulong[] atOrAbove, ulong[] counts, CSummary[] groups, bool hasHistogram)
    {
        this.total = raw.Summary;
        this.column = raw.Column;
        this.firstRow = raw.FirstRow;
        this.low = raw.Low;
        this.high = raw.High;
        this.histBelow = raw.HistBelow;
        this.histAbove = raw.HistAbove;
        this.limitValues = limits;
        this.below = below;
        this.atOrAbove = atOrAbove;
        this.counts = counts;
        this.groupRaw = groups;
        this.hasHistogram = hasHistogram;
    }

    /// <summary>Gets the summary of all rows of the result column.</summary>
    public Summary Summary => Convert(this.total);

    /// <summary>Gets, for each limit, the rows below it and the rows at or above it.</summary>
    public IReadOnlyList<LimitCount> Limits =>
        Enumerable.Range(0, this.limitValues.Length).Select(k => new LimitCount(this.limitValues[k], this.below[k], this.atOrAbove[k])).ToArray();

    /// <summary>Gets the histogram, or null when none was asked for.</summary>
    public Histogram? Histogram => this.hasHistogram ? new Histogram(this.low, this.high, (ulong[])this.counts.Clone(), this.histBelow, this.histAbove) : null;

    /// <summary>Gets one summary for each group number from 0.</summary>
    public IReadOnlyList<Summary> Groups => this.groupRaw.Select(Convert).ToArray();

    /// <summary>
    /// Joins the statistics of two parts of equal shape (the same limits, histogram edges and bins, and groups).
    /// The library does the arithmetic. The result equals the statistics of one call over all rows, up to the last bits of the mean and deviation.
    /// </summary>
    /// <param name="other">The statistics of the other part.</param>
    /// <returns>The statistics of both parts.</returns>
    /// <exception cref="ArgumentException">The shapes differ.</exception>
    public Statistics Merge(Statistics other)
    {
        Loader.Ensure();
        CStats a = this.Raw(out double[] la, out ulong[] ba, out ulong[] aa, out ulong[] ca, out CSummary[] ga);
        CStats b = other.Raw(out double[] lb, out ulong[] bb, out ulong[] ab, out ulong[] cb, out CSummary[] gb);
        fixed (double* pla = la)
        fixed (ulong* pba = ba)
        fixed (ulong* paa = aa)
        fixed (ulong* pca = ca)
        fixed (CSummary* pga = ga)
        fixed (double* plb = lb)
        fixed (ulong* pbb = bb)
        fixed (ulong* pab = ab)
        fixed (ulong* pcb = cb)
        fixed (CSummary* pgb = gb)
        {
            a.Limits = pla;
            a.Below = pba;
            a.AtOrAbove = paa;
            a.BinCounts = pca;
            a.Groups = pga;
            b.Limits = plb;
            b.Below = pbb;
            b.AtOrAbove = pab;
            b.BinCounts = pcb;
            b.Groups = pgb;
            int rc = Steam.StatsMerge(&a, &b);
            if (rc != 0)
            {
                throw new ArgumentException($"statistics cannot be merged (code {rc}): the shapes differ");
            }
        }

        return new Statistics(a, la, ba, aa, ca, ga, this.hasHistogram);
    }

    private static Summary Convert(CSummary c) => new(
        c.Count,
        c.Failed,
        c.Mean,
        c.Variance,
        c.StdDev,
        c.HasMin != 0 ? (c.MinRow, c.Min) : null,
        c.HasMax != 0 ? (c.MaxRow, c.Max) : null);

    private CStats Raw(out double[] l, out ulong[] b, out ulong[] a, out ulong[] c, out CSummary[] g)
    {
        l = (double[])this.limitValues.Clone();
        b = (ulong[])this.below.Clone();
        a = (ulong[])this.atOrAbove.Clone();
        c = (ulong[])this.counts.Clone();
        g = (CSummary[])this.groupRaw.Clone();
        return new CStats
        {
            Size = (nuint)sizeof(CStats),
            Column = this.column,
            FirstRow = this.firstRow,
            Summary = this.total,
            NLimits = (nuint)l.Length,
            Bins = (nuint)c.Length,
            Low = this.low,
            High = this.high,
            HistBelow = this.histBelow,
            HistAbove = this.histAbove,
            NGroups = (nuint)g.Length,
        };
    }
}

public static unsafe partial class Steam
{
    [LibraryImport(Lib, EntryPoint = "rm_steam_stats_merge")]
    internal static partial int StatsMerge(CStats* target, CStats* other);
}

/// <summary>The arrays and the structure of one statistics call; pinned for the call, then read out.</summary>
internal sealed unsafe class StatisticsCall : IDisposable
{
    private const int MaxLimits = 16;
    private const int MaxGroups = 64;
    private readonly double[] limits;
    private readonly ulong[] below;
    private readonly ulong[] atOrAbove;
    private readonly ulong[] counts;
    private readonly CSummary[] groups;
    private readonly uint[] ids;
    private readonly bool hasHistogram;
    private readonly System.Buffers.MemoryHandle[] pins;
    private CStats raw;

    internal StatisticsCall(StatisticsRequest request)
    {
        this.limits = request.Limits ?? Array.Empty<double>();
        if (this.limits.Length > MaxLimits)
        {
            throw new ArgumentException($"at most {MaxLimits} limits");
        }

        (double low, double high, int bins) = request.Histogram ?? (0.0, 0.0, 0);
        if (request.Histogram != null && (bins < 1 || !(low < high)))
        {
            throw new ArgumentException("the histogram needs low < high and at least 1 bin");
        }

        int[] given = request.Groups ?? Array.Empty<int>();
        int nGroups = 0;
        foreach (int g in given)
        {
            if (g < 0 || g >= MaxGroups)
            {
                throw new ArgumentException($"group numbers are 0 to {MaxGroups - 1}");
            }

            nGroups = Math.Max(nGroups, g + 1);
        }

        this.ids = given.Select(g => (uint)g).ToArray();
        this.hasHistogram = request.Histogram != null;
        this.below = new ulong[Math.Max(this.limits.Length, 1)];
        this.atOrAbove = new ulong[Math.Max(this.limits.Length, 1)];
        this.counts = new ulong[Math.Max(bins, 1)];
        this.groups = new CSummary[Math.Max(nGroups, 1)];
        this.raw = new CStats
        {
            Size = (nuint)sizeof(CStats),
            Column = (nuint)request.Column,
            FirstRow = (ulong)request.FirstRow,
            NLimits = (nuint)this.limits.Length,
            Bins = (nuint)bins,
            Low = low,
            High = high,
            NGroups = (nuint)nGroups,
            NGroupIds = (nuint)this.ids.Length,
        };
        this.pins = new System.Buffers.MemoryHandle[6];
        double[] limitsPinned = this.limits.Length > 0 ? this.limits : new double[1];
        uint[] idsPinned = this.ids.Length > 0 ? this.ids : new uint[1];
        this.pins[0] = limitsPinned.AsMemory().Pin();
        this.pins[1] = this.below.AsMemory().Pin();
        this.pins[2] = this.atOrAbove.AsMemory().Pin();
        this.pins[3] = this.counts.AsMemory().Pin();
        this.pins[4] = idsPinned.AsMemory().Pin();
        this.pins[5] = this.groups.AsMemory().Pin();
        this.raw.Limits = (double*)this.pins[0].Pointer;
        this.raw.Below = (ulong*)this.pins[1].Pointer;
        this.raw.AtOrAbove = (ulong*)this.pins[2].Pointer;
        this.raw.BinCounts = (ulong*)this.pins[3].Pointer;
        this.raw.GroupIds = (uint*)this.pins[4].Pointer;
        this.raw.Groups = (CSummary*)this.pins[5].Pointer;
    }

    internal int Run(int function, nuint rows, double** inputs, nuint* lens, double** outputs, int* status)
    {
        fixed (CStats* p = &this.raw)
        {
            return Steam.CallBatchStats(function, rows, inputs, lens, outputs, status, p);
        }
    }

    internal Statistics Result() =>
        new(this.raw, (double[])this.limits.Clone(), (ulong[])this.below.Clone(), (ulong[])this.atOrAbove.Clone(), (ulong[])this.counts.Clone(), (CSummary[])this.groups.Clone(), this.hasHistogram);

    public void Dispose()
    {
        foreach (System.Buffers.MemoryHandle pin in this.pins)
        {
            pin.Dispose();
        }
    }
}
