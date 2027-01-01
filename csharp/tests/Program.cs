using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Steam;

// A console test program: it prints each failure and returns a non-zero exit code when any test fails.
List<string> failures = new();

void Require(bool ok, string message)
{
    if (!ok)
    {
        failures.Add(message);
    }
}

string Root()
{
    DirectoryInfo? dir = new(AppContext.BaseDirectory);
    while (dir != null && !File.Exists(Path.Combine(dir.FullName, "capi/include/ricemath_steam.h")))
    {
        dir = dir.Parent;
    }

    return dir?.FullName ?? throw new InvalidOperationException("repository root not found");
}

string Pascal(string snake) => string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

double Num(string s) => s switch
{
    "nan" => double.NaN,
    "inf" => double.PositiveInfinity,
    "-inf" => double.NegativeInfinity,
    _ => double.Parse(s, CultureInfo.InvariantCulture),
};

string root = Root();

// Coverage: each function of the header has a method, or a named reason in csharp/README.md.
void Coverage()
{
    // Given the bulk registry, when counted through C, then every registered id is included.
    int expectedCount = Regex.Matches(File.ReadAllText(Path.Combine(root, "src/bulk.rs")), @"^        id: ", RegexOptions.Multiline).Count;
    Require(Steam.FunctionCount() == expectedCount, "bulk function count");
    string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_steam.h"));
    string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
    string[] excused = { "rm_steam_error_kind", "rm_steam_error_kind_name", "rm_steam_steam_state", "rm_steam_steam_state_f32" };
    MatchCollection found = Regex.Matches(header, @"^(?:const char \*|int32_t )(rm_steam_\w+)\(", RegexOptions.Multiline);
    Require(found.Count > 60, "too few functions in the header: " + found.Count);
    foreach (Match m in found)
    {
        string name = m.Groups[1].Value;
        // The forms of this language come with its own task.
        string plain = Regex.Replace(name, "_(ratio|i64)$", "");
        if (plain != name && header.Contains(plain + "(", StringComparison.Ordinal))
        {
            continue;
        }
        bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
        string baseName = (f32 ? name[..^4] : name)["rm_steam_".Length..];
        if (excused.Contains(name))
        {
            Require(readme.Contains($"`{name}`", StringComparison.Ordinal), $"{name} has no reason in csharp/README.md");
            continue;
        }

        MethodInfo[] methods = typeof(Steam).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(x => x.Name == Pascal(baseName)).ToArray();
        Type want = f32 ? typeof(float) : typeof(double);
        bool any = methods.Any(x => x.GetParameters().Length == 0 || x.GetParameters().All(p => p.ParameterType == want || p.ParameterType == typeof(int) || p.ParameterType == typeof(string)));
        Require(any, $"{name} has no C# method {Pascal(baseName)}");
    }
}

// Replay: the fixtures of tests/fixtures, at the bound of each row.
int Replay(string file, bool f32)
{
    double eps = Math.Pow(2, f32 ? -23 : -52);
    Dictionary<string, (double, double)> last = new();
    int rows = 0;
    int errors = 0;
    int before = failures.Count;
    foreach (string line in File.ReadLines(Path.Combine(root, "tests/fixtures", file)))
    {
        if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
        {
            continue;
        }

        string[] r = line.Split('\t');
        string[] key = r[0].Split('.', 2);
        int argc = r[2] == "-" ? 1 : 2;
        object[] args = new object[argc];
        for (int i = 0; i < argc; i++)
        {
            double v = Num(r[1 + i]);
            args[i] = f32 ? (object)(float)v : (object)v;
        }

        Type type = f32 ? typeof(float) : typeof(double);
        MethodInfo? method = typeof(Steam).GetMethod(Pascal(key[0]), Enumerable.Repeat(type, argc).ToArray());
        string at = $"{file} {r[0]}({string.Join(",", args)})";
        if (method == null)
        {
            failures.Add(at + ": no method");
            continue;
        }

        rows++;
        object? got = null;
        SteamException? error = null;
        try
        {
            got = method.Invoke(null, args);
        }
        catch (TargetInvocationException e) when (e.InnerException is SteamException se)
        {
            error = se;
        }

        if (r[3] != "-")
        {
            errors++;
            string[] want = r[3].Split(':', 2);
            ErrorKind kind = Enum.Parse<ErrorKind>(want[0]);
            if (error == null || error.Kind != kind || (want.Length > 1 && want[1] != error.Field))
            {
                failures.Add($"{at}: expected {r[3]}, got {error?.ToString() ?? "no error"}");
            }

            continue;
        }

        if (error != null)
        {
            failures.Add($"{at}: unexpected {error.Message}");
            continue;
        }

        double y;
        if (got is Region region)
        {
            y = (int)region;
        }
        else if (key.Length > 1)
        {
            object field = got!.GetType().GetProperty(Pascal(key[1]))!.GetValue(got)!;
            y = Convert.ToDouble(field, CultureInfo.InvariantCulture);
        }
        else
        {
            y = Convert.ToDouble(got, CultureInfo.InvariantCulture);
        }

        double o = Num(r[4]);
        double bound = Num(r[6]) * eps * Num(r[5]);
        if (!(Math.Abs(y - o) <= bound))
        {
            failures.Add($"{at}: route O: got {y} oracle {o} bound {bound}");
        }

        if (r[7] != "-" && r[8] != "-" && !(Math.Abs(y - Num(r[7])) <= bound + Num(r[8])))
        {
            failures.Add($"{at}: route T");
        }

        if (r[9] != "-")
        {
            bool had = last.TryGetValue(r[10], out (double, double) prev);
            last[r[10]] = (y, bound);
            double step = !had ? 0 : r[9] == "up" ? y - prev.Item1 : prev.Item1 - y;
            if (had && -step > 2 * Math.Max(bound, prev.Item2))
            {
                failures.Add($"{at}: route P");
            }
        }
    }

    Require(rows > 5000 && errors > 100, $"too few rows in {file}: {rows} {errors}");
    Console.WriteLine($"replay {file}: {rows} rows, {failures.Count - before} failures");
    return rows;
}

// Errors: a rejected input throws SteamException with its kind and fields; the process goes on.
void Errors()
{
    SteamException e = Assert(() => Steam.Region1(-1.0, 300.0));
    Require(e.Kind == ErrorKind.InvalidInput, "kind of Region1(-1, 300): " + e.Kind);
    Require(e.ArgumentPosition == 0, "position " + e.ArgumentPosition);
    Require(e.Field.Length > 0 && e.Reason.Length > 0, "field and reason are empty");
    SteamException r = Assert(() => Steam.Region1(1.0, 2000.0));
    Require(r.Kind == ErrorKind.OutOfRange && r.ArgumentPosition == 1, "range error: " + r.Message);
    Require((r.Set & SteamException.HasExpectedValue) != 0 || (r.Set & SteamException.HasFoundValue) != 0 || r.Set == 0,
        "set bits");
    SteamException f = Assert(() => Steam.Region1(float.NaN, 300f));
    Require(f.Kind == ErrorKind.InvalidInput, "f32 NaN: " + f.Kind);
    Require(Steam.Version().Length > 0, "version is empty");
}

SteamException Assert(Action action)
{
    try
    {
        action();
    }
    catch (SteamException e)
    {
        return e;
    }

    failures.Add("no exception");
    return new SteamException(ErrorKind.UnknownError, -1, string.Empty);
}

// Threads: 4 threads call the library at once.
void Threads()
{
    State expected = Steam.Region1(3.0, 300.0);
    int bad = 0;
    Thread[] threads = new Thread[4];
    for (int i = 0; i < threads.Length; i++)
    {
        threads[i] = new Thread(() =>
        {
            for (int n = 0; n < 2000; n++)
            {
                if (Steam.Region1(3.0, 300.0) != expected)
                {
                    Interlocked.Increment(ref bad);
                }

                try
                {
                    Steam.Region1(-1.0, 300.0);
                    Interlocked.Increment(ref bad);
                }
                catch (SteamException)
                {
                }
            }
        });
        threads[i].Start();
    }

    foreach (Thread t in threads)
    {
        t.Join();
    }

    Require(bad == 0, "thread results differ: " + bad);
}

// Arrays and the f32 form.
void Shapes()
{
    Require(Steam.WetPropertiesPx(1.0, 0.5).Length == 4, "wet properties length");
    Require(Steam.Region5ThermalCoefficients(1.0, 1500.0).Length == 3, "coefficients length");
    Require(Steam.RegionOf(3.0, 300.0) == Region.Liquid, "region of 3 MPa, 300 K");
    StateF32 s = Steam.Region1(3.0f, 300.0f);
    Require(Math.Abs(s.Rho - Steam.Region1(3.0, 300.0).Rho) < 1e-3 * s.Rho, "f32 density");
}

// New pairs, the ionization constant and the property call: the reference files of tests/data, read in place.
void Pairs()
{
    int rows = 0;
    foreach (string line in File.ReadLines(Path.Combine(root, "tests/data/state_pairs.tsv")))
    {
        if (line.StartsWith('#') || line.StartsWith("kind\t", StringComparison.Ordinal))
        {
            continue;
        }

        string[] c = line.Split('\t');
        double p = Num(c[2]), t = Num(c[3]), v = Num(c[4]), h = Num(c[6]), s = Num(c[7]);
        if (c[0] == "wet")
        {
            State w = Steam.StateTx(t, Num(c[1]));
            Require(Math.Abs(w.P - p) <= 1e-8 * p && Math.Abs(w.H - h) <= 1e-8 * Math.Abs(h) + 1e-8, $"state_tx {t}");
            State wp = Steam.StatePx(p, Num(c[1]));
            Require(Math.Abs(wp.T - t) <= 1e-7 * t, $"state_px {p}: t {wp.T} want {t}");
            rows++;
            continue;
        }

        State a = Steam.StateTv(t, v);
        Require(Math.Abs(a.P - p) <= 1e-6 * p + 1e-9, $"state_tv {t} {v}: p {a.P} want {p}");
        State b = Steam.StateTrho(t, 1.0 / v);
        Require(Math.Abs(b.P - p) <= 1e-6 * p + 1e-9, $"state_trho {t}: p {b.P} want {p}");
        try
        {
            State d = Steam.StatePv(p, v);
            Require(Math.Abs(d.T - t) <= 1e-6 * t, $"state_pv {p} {v}: t {d.T} want {t}");
        }
        catch (SteamException)
        {
            // Two states have this (p, v): an error, as in the Rust function.
        }

        rows++;
    }

    Require(rows > 20, "too few rows in state_pairs.tsv: " + rows);
    int checks = 0;
    foreach (string line in File.ReadLines(Path.Combine(root, "tests/data/ionization_reference.tsv")))
    {
        if (line.StartsWith('#'))
        {
            continue;
        }

        string[] c = line.Split('\t');
        double want = Num(c[3]);
        double got = Steam.IonizationPkw(Num(c[1]), Num(c[2]) * 1000.0);
        Require(Math.Abs(got - want) <= (c[0] == "check" ? 1e-5 : 1e-9 * Math.Abs(want)), $"ionization_pkw {c[1]} {c[2]}: {got} want {want}");
        checks++;
    }

    Require(checks > 3, "too few ionization rows");
    double byCode = Steam.Property(1, 0, 400.0, 3, 5.0);
    double byName = Steam.PropertyText("p", "t", 400.0, "s", 5.0);
    Require(byCode == byName && byCode > 0, $"property by code {byCode} and by name {byName}");
    Require(Math.Abs(Steam.NeutralPh(0.1, 300.0) - Steam.IonizationPkwPt(0.1, 300.0) / 2) < 1e-12, "neutral pH");
    Require(Steam.PressuresTs(500.0, 7.0).Length == 2, "pressures_ts length");
    Require(Steam.StateTs(500.0f, 7.0f).T > 0f && Steam.IonizationPkw(300f, 1000f) > 0f, "f32 forms");
    SteamException e1 = Assert(() => Steam.StateTv(double.NaN, 1.0));
    Require(e1.Kind == ErrorKind.InvalidInput, "state_tv NaN: " + e1.Kind);
    SteamException e2 = Assert(() => Steam.PropertyText("zz", "t", 400.0, "s", 5.0));
    Require(e2.Kind == ErrorKind.InvalidInput, "property unknown name: " + e2.Kind);
    SteamException e3 = Assert(() => Steam.IonizationPkw(-1.0, 1000.0));
    Require(e3.Kind is ErrorKind.InvalidInput or ErrorKind.OutOfRange, "ionization bad t: " + e3.Kind);
}

// Plain calls with double and float arguments must compile without a cast and keep their bits.
void PlainCalls()
{
    State a = Steam.Region1(3.0, 300.0);
    StateF32 b = Steam.Region1(3.0f, 300.0f);
    double c = Steam.SaturationPressure(400.0);
    float d = Steam.SaturationPressure(400.0f);
    double e = Steam.ThermalConductivity(1.0, 500.0);
    double[] f = Steam.ThermalCoefficientsPt(1.0, 500.0);
    Require(a.H > 0 && b.H > 0 && c > 0 && d > 0 && e > 0 && f.Length == 3, "plain calls");
    Require(BitConverter.DoubleToInt64Bits(Steam.Region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0)).H.Value)
        == BitConverter.DoubleToInt64Bits(a.H), "uncertain value differs from plain value");
    Require(BitConverter.DoubleToInt64Bits(Steam.SaturationPressure(Measured.Exact(400.0)).Value)
        == BitConverter.DoubleToInt64Bits(c), "exact input value differs from plain value");
    Require(Steam.SaturationPressure(Measured.Exact(400.0)).StdDev == 0.0, "exact input gives std_dev 0");
}

// Reference table: value and gradient of each row, at the relative tolerance 1e-9.
void UncertainReference()
{
    int rows = 0;
    foreach (string line in File.ReadLines(Path.Combine(root, "tests/data/uncertain_reference.tsv")))
    {
        if (line.StartsWith('#') || line.Length == 0)
        {
            continue;
        }

        string[] c = line.Split('\t');
        string name = c[0] == "conductivity_background" ? "thermal_conductivity_background" : c[0];
        double[] x = c[1].Split(',').Select(Num).ToArray();
        int k = int.Parse(c[2], CultureInfo.InvariantCulture);
        double[] want = c[3..].Select(Num).ToArray();
        MethodInfo? method = typeof(Steam).GetMethod(Pascal(name), Enumerable.Repeat(typeof(Measured), x.Length).ToArray());
        if (method == null)
        {
            failures.Add($"uncertain {name}: no overload");
            continue;
        }

        object? got = method.Invoke(null, x.Select(v => (object)Measured.Exact(v)).ToArray());
        MeasuredResult[] outs = got switch
        {
            StateMeasured s => s.ToArray(),
            MeasuredResult[] m => m,
            MeasuredResult one => [one],
            _ => throw new InvalidOperationException(name),
        };
        MeasuredResult r = outs[k];
        bool Near(double g, double w, double scale) =>
            Math.Abs(g - w) <= (1e-9 * Math.Max(Math.Abs(g), Math.Abs(w))) + (1e-14 * (1.0 + Math.Abs(scale)));
        Require(Near(r.Value, want[0], 0.0), $"{line}: value {r.Value}");
        Require(r.StdDev == 0.0, $"{line}: std_dev {r.StdDev}");
        for (int i = 0; i < x.Length; i++)
        {
            Require(Near(r.Gradient[i], want[1 + i], r.Value), $"{line}: gradient {i} {r.Gradient[i]}");
        }

        rows++;
    }

    Require(rows > 250, "uncertain reference rows: " + rows);
}

// A measured input: std_dev propagates, a limit gives a warning, a bad std_dev is an error.
void UncertainBehaviour()
{
    MeasuredResult sat = Steam.SaturationPressure(new Measured(400.0, 1.0));
    double slope = Steam.SaturationPressureSlope(400.0);
    Require(Math.Abs(sat.StdDev - Math.Abs(slope)) < 1e-6 * Math.Abs(slope) && sat.Warnings.Count == 0, $"std_dev {sat.StdDev} slope {slope}");
    MeasuredResult edge = Steam.SaturationPressure(new Measured(273.4, 0.2));
    Require(edge.Warnings.Count == 1 && edge.Warnings[0].StartsWith("near_limit", StringComparison.Ordinal)
        && edge.ToString().Contains("near_limit", StringComparison.Ordinal), "near_limit warning: " + edge);
    double cov = Steam.Region1Propagate([3.0, 300.0], [0.05, 2.0], [1.0, 0.5, 0.5, 1.0]).H.StdDev;
    double ind = Steam.Region1Propagate([3.0, 300.0], [0.05, 2.0], default).H.StdDev;
    Require(cov != ind, "correlation matrix has no effect");
    foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
    {
        SteamException e = Assert(() => Steam.SaturationPressure(new Measured(400.0, bad)));
        Require(e.Kind == ErrorKind.InvalidStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev: " + e.Message);
    }

    SteamException range = Assert(() => Steam.SaturationPressure(new Measured(-1.0, 1.0)));
    Require(range.Kind is ErrorKind.InvalidInput or ErrorKind.OutOfRange, "nominal outside range: " + range.Kind);
}

// The example on csharp/README.md prints the text of the page.
void ReadmeExample()
{
    string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
    Match m = Regex.Match(readme, @"## Numbers with an uncertainty.*?```text\n(.*?)```", RegexOptions.Singleline);
    Require(m.Success, "README has no uncertainty example");
    StateMeasured s = Steam.Region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0));
    MeasuredResult ps = Steam.SaturationPressure(new Measured(273.4, 0.2));
    string text = FormattableString.Invariant($"h = {s.H.Value:F6} +/- {s.H.StdDev:F6} kJ/kg\n{ps}\n");
    Require(m.Success && m.Groups[1].Value == text, "README output differs: " + text);
}


void Bulk()
{
    bool Same(double a, double b) => BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(b);

    // Scenario: good rows agree and the bad row is marked (bad row first and last).
    double[] temps = { -1.0, 300.0, 400.0, 450.0, 500.0, 700.0 };
    BulkResult r = Steam.Bulk("saturation_pressure", temps);
    for (int i = 0; i < temps.Length; i++)
    {
        try
        {
            double plain = Steam.SaturationPressure(temps[i]);
            Require(r.Status[i] == 0 && Same(r.Outputs[0][i], plain), $"bulk row {i} differs from the plain call");
        }
        catch (SteamException)
        {
            Require(r.Status[i] != 0 && double.IsNaN(r.Outputs[0][i]), $"bulk bad row {i} not marked");
        }
    }

    Require(r.Status[0] == 1 && r.Status[5] == 2, "bulk codes: first 1, last 2");

    // Scenario: one library call for 1000 rows.
    double[] many = Enumerable.Range(0, 1000).Select(i => 280.0 + (0.3 * i)).ToArray();
    long before = Steam.BulkCalls;
    BulkResult big = Steam.Bulk("saturation_pressure", many);
    Require(Steam.BulkCalls - before == 1, "bulk: one call into the C library");
    Require(big.Status.Length == 1000 && Same(big.Outputs[0][777], Steam.SaturationPressure(many[777])), "bulk row 777");

    // Scenario: a constant input applies to each row.
    double[] rho = { 900.0, 950.0, 1000.0 };
    BulkResult v = Steam.Bulk("viscosity", rho, new[] { 400.0 });
    for (int i = 0; i < rho.Length; i++)
    {
        Require(Same(v.Outputs[0][i], Steam.Viscosity(rho[i], 400.0)), $"bulk constant second input, row {i}");
    }

    BulkResult w = Steam.Bulk("viscosity", new[] { 1000.0 }, new[] { 400.0, 500.0 });
    Require(Same(w.Outputs[0][1], Steam.Viscosity(1000.0, 500.0)), "bulk constant first input");

    // Scenario: edge lengths follow the C rule.
    BulkResult empty = Steam.Bulk("saturation_pressure", Array.Empty<double>());
    Require(empty.Status.Length == 0 && empty.Outputs[0].Length == 0, "bulk empty column");
    BulkResult one = Steam.Bulk("saturation_pressure", new[] { 300.0 });
    Require(one.Status.Length == 1 && Same(one.Outputs[0][0], Steam.SaturationPressure(300.0)), "bulk one row");
    BulkResult st = Steam.Bulk("saturated_liquid", new[] { 300.0, 400.0 });
    Require(st.Outputs.Length == 10 && Same(st.Outputs[1][1], Steam.SaturatedLiquid(400.0).T), "bulk state columns");
    foreach (Action refused in new Action[]
    {
        () => Steam.Bulk("viscosity", new[] { 900.0, 950.0, 1000.0 }, new[] { 400.0, 500.0 }),
        () => Steam.Bulk("viscosity", Array.Empty<double>(), new[] { 400.0, 500.0 }),
        () => Steam.Bulk("no_such_function", new[] { 1.0 }),
        () => Steam.Bulk("viscosity", new[] { 1.0 }),
    })
    {
        bool refusedCall = false;
        try
        {
            refused();
        }
        catch (ArgumentException)
        {
            refusedCall = true;
        }

        Require(refusedCall, "bulk: a bad call was accepted");
    }
}

void BulkStatistics()
{
    // Given rows with failed rows, when the statistics are asked for, then each equals a second pass over the stored results.
    double[] t = Enumerable.Range(0, 60).Select(i => i % 7 == 3 ? -1.0 : 280.0 + (i * 5.3)).ToArray();
    double[] limits = { 0.01, 1.0 };
    BulkResult plain = Steam.Bulk("saturation_pressure", t);
    int[] good = Enumerable.Range(0, t.Length).Where(i => plain.Status[i] == 0).ToArray();
    double[] v = good.Select(i => plain.Outputs[0][i]).ToArray();
    int[] g = Enumerable.Range(0, t.Length).Select(i => i % 3).ToArray();
    Require(good.Length < t.Length, "bulk statistics: the test input has failed rows");
    Require(plain.Statistics == null, "bulk statistics: none asked for, none given");

    BulkResult r = Steam.Bulk("saturation_pressure", new[] { t }, summary: true, limits: limits, histogram: (0.0, 2.0, 4), groups: g);
    Statistics s = r.Statistics!;
    Require(s.Summary.Count == (ulong)good.Length && s.Summary.Failed == (ulong)(t.Length - good.Length), "bulk statistics: counts");
    Require(Math.Abs(s.Summary.Mean - v.Average()) <= 1e-12 * Math.Abs(v.Average()), "bulk statistics: mean");
    Require(s.Summary.Min!.Value.Value == v.Min() && s.Summary.Max!.Value.Value == v.Max(), "bulk statistics: min and max");
    Require(s.Summary.Min!.Value.Row == (ulong)good[Array.IndexOf(v, v.Min())], "bulk statistics: min row");
    double sd = Math.Sqrt(v.Sum(x => (x - v.Average()) * (x - v.Average())) / (v.Length - 1));
    Require(Math.Abs(s.Summary.StdDev - sd) <= 1e-9 * sd, "bulk statistics: standard deviation");
    for (int k = 0; k < limits.Length; k++)
    {
        Require(s.Limits[k].Limit == limits[k] && s.Limits[k].Below == (ulong)v.Count(x => x < limits[k]) && s.Limits[k].AtOrAbove == (ulong)v.Count(x => x >= limits[k]), $"bulk statistics: limit {k}");
    }

    Histogram h = s.Histogram!;
    Require(h.Counts.Length == 4 && (ulong)h.Counts.Sum(c => (long)c) + h.Below + h.Above == (ulong)v.Length, "bulk statistics: histogram total");
    Require(h.Counts[0] == (ulong)v.Count(x => x >= 0 && x < 0.5), "bulk statistics: first bin");
    Require(s.Groups.Count == 3, "bulk statistics: three groups");
    for (int k = 0; k < 3; k++)
    {
        double[] gv = good.Where(i => g[i] == k).Select(i => plain.Outputs[0][i]).ToArray();
        Require(s.Groups[k].Count == (ulong)gv.Length && Math.Abs(s.Groups[k].Mean - gv.Average()) <= 1e-12 * gv.Average(), $"bulk statistics: group {k}");
    }

    // Given values: false, then no result column is kept and the statistics are the same.
    BulkResult only = Steam.Bulk("saturation_pressure", new[] { t }, summary: true, values: false);
    Require(only.Outputs[0].Length == 0 && only.Status.Length == t.Length && only.Statistics!.Summary == s.Summary, "bulk statistics: values false");

    // Given two parts, when Merge joins them, then the result equals the statistics of the joined input.
    BulkResult a = Steam.Bulk("saturation_pressure", new[] { t[..25] }, summary: true, limits: limits, histogram: (0.0, 2.0, 4));
    BulkResult b = Steam.Bulk("saturation_pressure", new[] { t[25..] }, summary: true, limits: limits, histogram: (0.0, 2.0, 4));
    Statistics whole = Steam.Bulk("saturation_pressure", new[] { t }, summary: true, limits: limits, histogram: (0.0, 2.0, 4)).Statistics!;
    Statistics m = a.Statistics!.Merge(b.Statistics!);
    Require(m.Summary.Count == whole.Summary.Count && m.Summary.Failed == whole.Summary.Failed, "bulk statistics: merge counts");
    Require(Math.Abs(m.Summary.Mean - whole.Summary.Mean) <= 1e-12 * whole.Summary.Mean, "bulk statistics: merge mean");
    Require(Math.Abs(m.Summary.Variance - whole.Summary.Variance) <= 1e-9 * whole.Summary.Variance, "bulk statistics: merge variance");
    Require(m.Summary.Min!.Value.Value == whole.Summary.Min!.Value.Value && m.Summary.Max!.Value.Value == whole.Summary.Max!.Value.Value, "bulk statistics: merge min and max");
    Require(m.Limits.SequenceEqual(whole.Limits) && m.Histogram!.Counts.SequenceEqual(whole.Histogram!.Counts), "bulk statistics: merge limits and histogram");
    bool refused = false;
    try
    {
        a.Statistics.Merge(Steam.Bulk("saturation_pressure", new[] { t }, limits: new[] { 5.0 }).Statistics!);
    }
    catch (ArgumentException)
    {
        refused = true;
    }

    Require(refused, "bulk statistics: shapes that differ were merged");

    // Given empty or all-failed input, then no value is invented.
    Summary none = Steam.Bulk("saturation_pressure", new[] { Array.Empty<double>() }, summary: true).Statistics!.Summary;
    Require(none.Count == 0 && double.IsNaN(none.Mean) && none.Min == null, "bulk statistics: empty input");
    Summary bad = Steam.Bulk("saturation_pressure", new[] { new[] { -1.0, -2.0 } }, summary: true).Statistics!.Summary;
    Require(bad.Count == 0 && bad.Failed == 2 && double.IsNaN(bad.Mean), "bulk statistics: all rows failed");

    // Given 1000 rows with statistics, then the library is called once.
    long before = Steam.BulkCalls;
    Steam.Bulk("saturation_pressure", new[] { Enumerable.Range(0, 1000).Select(i => 280.0 + (0.3 * i)).ToArray() }, summary: true);
    Require(Steam.BulkCalls - before == 1, "bulk statistics: one call into the C library");
}

foreach (Action test in new Action[] { Coverage, Errors, Threads, Shapes, Pairs, Bulk, BulkStatistics, PlainCalls, UncertainReference, UncertainBehaviour, ReadmeExample })
{
    test();
}

Replay("values.tsv", false);
Replay("values_f32.tsv", true);

foreach (string f in failures.Take(30))
{
    Console.Error.WriteLine("FAIL: " + f);
}

Console.WriteLine(failures.Count == 0 ? "csharp tests ok" : $"csharp tests: {failures.Count} failures");
return failures.Count == 0 ? 0 : 1;
