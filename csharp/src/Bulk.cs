using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>The columns of one bulk call.</summary>
/// <param name="Outputs">One column for each result of the function; a state function gives p, t, rho, v, u, h, s, cp, cv, w.</param>
/// <param name="Status">One code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value. A bad row has NaN results.</param>
/// <param name="Statistics">The statistics of the call, or null when none was asked for.</param>
public sealed record BulkResult(double[][] Outputs, int[] Status, Statistics? Statistics = null);

public static unsafe partial class Steam
{
    /// <summary>Returns the number of functions in the C bulk registry.</summary>
    /// <returns>The number of valid bulk function ids.</returns>
    public static int FunctionCount()
    {
        Loader.Ensure();
        return rm_steam_function_count();
    }

    [LibraryImport(Lib, EntryPoint = "rm_steam_function_count")]
    private static partial int rm_steam_function_count();

    private static long bulkCalls;

    /// <summary>Gets the number of calls into the C library that <see cref="Bulk(string, double[][])"/> has made.</summary>
    public static long BulkCalls => Interlocked.Read(ref bulkCalls);

    [LibraryImport(Lib, EntryPoint = "rm_steam_function_id", StringMarshalling = StringMarshalling.Utf8)]
    private static partial int rm_steam_function_id(string name);

    [LibraryImport(Lib, EntryPoint = "rm_steam_function_shape")]
    private static partial int rm_steam_function_shape(int function, nuint* inputs, nuint* outputs);

    [LibraryImport(Lib, EntryPoint = "rm_steam_call_batch_stats")]
    internal static partial int CallBatchStats(int function, nuint rows, double** inputs, nuint* lens, double** outputs, int* status, CStats* stats);

    [LibraryImport(Lib, EntryPoint = "rm_steam_call_batch")]
    private static partial int rm_steam_call_batch(int function, nuint rows, double** inputs, nuint* lens, double** outputs, int* status);

    /// <summary>
    /// Calculates the function of this name for a whole column with one call into the C library.
    /// Each input is an array of the rows, or of one value that is used for every row.
    /// </summary>
    /// <param name="name">The function name, as in the table of the bulk call.</param>
    /// <param name="columns">One array for each input.</param>
    /// <returns>The result columns and one status code for each row.</returns>
    /// <exception cref="ArgumentException">An unknown name, a wrong number of columns, or a length that is not the rows and not 1.</exception>
    public static BulkResult Bulk(string name, params double[][] columns)
    {
        return Bulk(name, columns, new StatisticsRequest());
    }

    /// <summary>
    /// The bulk call with statistics. The library calculates them inside the same one call; with no
    /// statistics asked for, the call is the plain bulk call.
    /// </summary>
    /// <param name="name">The function name, as in the table of the bulk call.</param>
    /// <param name="columns">One array for each input.</param>
    /// <param name="summary">True to ask for the summary of result column <paramref name="column"/>.</param>
    /// <param name="limits">At most 16 limits: rows below each and rows at or above it.</param>
    /// <param name="histogram">Low edge, high edge and number of bins.</param>
    /// <param name="groups">One group number (0 to 63) for each row from <paramref name="firstRow"/>.</param>
    /// <param name="values">False to keep no result column: only the statistics and the status come back.</param>
    /// <param name="column">The result column to summarize, from 0.</param>
    /// <param name="firstRow">The row number of the first row of the call (for group numbers and row numbers).</param>
    /// <returns>The result, with <see cref="BulkResult.Statistics"/> set when statistics were asked for.</returns>
    /// <exception cref="ArgumentException">As the plain bulk call, or a statistics parameter that is not allowed.</exception>
    public static BulkResult Bulk(
        string name,
        double[][] columns,
        bool summary = false,
        double[]? limits = null,
        (double Low, double High, int Bins)? histogram = null,
        int[]? groups = null,
        bool values = true,
        int column = 0,
        long firstRow = 0)
    {
        return Bulk(name, columns, new StatisticsRequest(summary, limits, histogram, groups, values, column, firstRow));
    }

    private static BulkResult Bulk(string name, double[][] columns, StatisticsRequest request)
    {
        Loader.Ensure();
        int id = rm_steam_function_id(name);
        if (id < 0)
        {
            throw new ArgumentException($"unknown bulk function: {name}");
        }

        nuint nIn;
        nuint nOut;
        if (rm_steam_function_shape(id, &nIn, &nOut) != 0)
        {
            throw new ArgumentException($"no shape for bulk function: {name}");
        }

        if (columns.Length != (int)nIn)
        {
            throw new ArgumentException($"{name} takes {nIn} columns, got {columns.Length}");
        }

        int rows = 0;
        bool allOne = true;
        foreach (double[] c in columns)
        {
            if (c.Length != 1)
            {
                allOne = false;
                rows = Math.Max(rows, c.Length);
            }
        }

        if (rows == 0 && allOne)
        {
            rows = 1;
        }

        int inCount = (int)nIn;
        int outCount = (int)nOut;
        double[] flat = new double[Math.Max(outCount * rows, 1)];
        int[] codes = new int[Math.Max(rows, 1)];
        double*[] inputPtrs = new double*[Math.Max(inCount, 1)];
        nuint[] lens = new nuint[Math.Max(inCount, 1)];
        double*[] outputPtrs = new double*[Math.Max(outCount, 1)];
        System.Buffers.MemoryHandle[] pins = new System.Buffers.MemoryHandle[inCount];
        double[] spare = new double[1];
        StatisticsCall? statsCall = null;
        try
        {
            for (int i = 0; i < inCount; i++)
            {
                Memory<double> memory = columns[i].Length > 0 ? columns[i] : spare;
                pins[i] = memory.Pin();
                inputPtrs[i] = (double*)pins[i].Pointer;
                lens[i] = (nuint)columns[i].Length;
            }

            fixed (double* outBase = flat)
            fixed (int* status = codes)
            fixed (double** inputs = inputPtrs)
            fixed (double** outputs = outputPtrs)
            fixed (nuint* lensPtr = lens)
            {
                for (int k = 0; k < outCount; k++)
                {
                    outputs[k] = outBase + ((long)k * rows);
                }

                Interlocked.Increment(ref bulkCalls);
                int rc;
                if (request.Wanted)
                {
                    statsCall = new StatisticsCall(request);
                    rc = statsCall.Run(id, (nuint)rows, inputs, lensPtr, request.Values ? outputs : null, status);
                }
                else
                {
                    rc = rm_steam_call_batch(id, (nuint)rows, inputs, lensPtr, outputs, status);
                }

                if (rc != 0)
                {
                    throw new ArgumentException($"bulk call {name} failed with code {rc} (-3: a length is not the rows and not 1)");
                }
            }
        }
        finally
        {
            statsCall?.Dispose();
            foreach (System.Buffers.MemoryHandle pin in pins)
            {
                pin.Dispose();
            }
        }

        double[][] result = new double[outCount][];
        for (int k = 0; k < outCount; k++)
        {
            result[k] = request.Wanted && !request.Values ? Array.Empty<double>() : flat.AsSpan(k * rows, rows).ToArray();
        }

        return new BulkResult(result, codes.AsSpan(0, rows).ToArray(), statsCall?.Result());
    }
}
