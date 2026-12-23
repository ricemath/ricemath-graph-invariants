using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.GraphInvariants;

// Console tests. The exit code is non-zero when a test fails.
internal static class Program
{
    private static int failures;
    private static int checks;

    private static void Check(bool ok, string what)
    {
        checks++;
        if (!ok)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + what);
        }
    }

    private static string Root()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_graphinv.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }
        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static IEnumerable<string[]> Rows(string file) =>
        File.ReadLines(file).Where(l => l.Length > 0 && l[0] != '#').Skip(1).Select(l => l.Split('\t'));

    private static Graph ParseGraph(string text)
    {
        string[] parts = text.Split(':');
        int n = int.Parse(parts[0], CultureInfo.InvariantCulture);
        var edges = new List<int>();
        if (parts[1].Length > 0)
        {
            foreach (string e in parts[1].Split(','))
            {
                string[] uv = e.Split('-');
                edges.Add(int.Parse(uv[0], CultureInfo.InvariantCulture));
                edges.Add(int.Parse(uv[1], CultureInfo.InvariantCulture));
            }
        }
        return GraphInvariants.GraphFromEdges(n, edges.ToArray());
    }

    private static string Pascal(string s) => string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static string Format(object? value)
    {
        switch (value)
        {
            case Poly p: return string.Join(";", p.Coefficients.Select(c => c.ToString(CultureInfo.InvariantCulture)));
            case Tutte t:
                var parts = new List<string> { t.XDegree.ToString(CultureInfo.InvariantCulture), t.YDegree.ToString(CultureInfo.InvariantCulture) };
                for (int i = 0; i <= t.XDegree; i++)
                {
                    for (int j = 0; j <= t.YDegree; j++) { parts.Add(t.Coefficient(i, j).ToString(CultureInfo.InvariantCulture)); }
                }
                return string.Join(";", parts);
            case IFormattable f: return f.ToString(null, CultureInfo.InvariantCulture);
            default: return value?.ToString() ?? string.Empty;
        }
    }

    private static void ReplayExact(string root)
    {
        foreach (string[] r in Rows(Path.Combine(root, "tests", "fixtures", "exact.tsv")))
        {
            MethodInfo? m = typeof(GraphInvariants).GetMethod(Pascal(r[0]));
            if (m is null) { Check(false, "no method for " + r[0]); continue; }
            var args = new List<object>();
            if (r[2] != "-") { args.Add(ParseGraph(r[2])); }
            if (r[3] != "-") { args.AddRange(r[3].Split(';').Select(x => (object)int.Parse(x, CultureInfo.InvariantCulture))); }
            string label = r[0] + " " + r[1];
            try
            {
                string got = Format(m.Invoke(null, args.ToArray()));
                Check(r[4] == "-" && got == r[5], label + ": got " + got + " want " + r[5]);
            }
            catch (TargetInvocationException e) when (e.InnerException is RiceMathException x)
            {
                string want = r[4];
                Check(want != "-" && want.StartsWith(x.Kind.ToString(), StringComparison.Ordinal), label + ": error " + x.Kind + " want " + want);
            }
        }
    }

    private static double[] ParseList(string s) =>
        s == "-" ? Array.Empty<double>() : s.Split(';').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static void ReplaySpectra(string root, string file, bool single)
    {
        double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
        foreach (string[] r in Rows(Path.Combine(root, "tests", "fixtures", file)))
        {
            Graph g = ParseGraph(r[2]);
            int len = int.Parse(r[3], CultureInfo.InvariantCulture);
            if (r[4] != "-")
            {
                RiceMathException? x = null;
                try
                {
                    var small = new double[len];
                    _ = r[0] switch
                    {
                        "adjacency_spectrum" => GraphInvariants.AdjacencySpectrum(g, small),
                        "laplacian_spectrum" => GraphInvariants.LaplacianSpectrum(g, small),
                        "signless_laplacian_spectrum" => GraphInvariants.SignlessLaplacianSpectrum(g, small),
                        _ => GraphInvariants.NormalizedLaplacianSpectrum(g, small),
                    };
                }
                catch (RiceMathException e) { x = e; }
                Check(x is not null && r[4].StartsWith(x.Kind.ToString(), StringComparison.Ordinal), $"{file} {r[0]} {r[1]}: error");
                continue;
            }
            double[] want = ParseList(r[5]);
            double scale = double.Parse(r[6], CultureInfo.InvariantCulture);
            double k = double.Parse(r[7], CultureInfo.InvariantCulture);
            double[] got;
            if (single)
            {
                var buf = new float[len];
                int c = r[0] switch
                {
                    "adjacency_spectrum" => GraphInvariants.AdjacencySpectrum(g, buf),
                    "laplacian_spectrum" => GraphInvariants.LaplacianSpectrum(g, buf),
                    "signless_laplacian_spectrum" => GraphInvariants.SignlessLaplacianSpectrum(g, buf),
                    _ => GraphInvariants.NormalizedLaplacianSpectrum(g, buf),
                };
                got = buf.Take(c).Select(x => (double)x).ToArray();
            }
            else
            {
                var buf = new double[len];
                int c = r[0] switch
                {
                    "adjacency_spectrum" => GraphInvariants.AdjacencySpectrum(g, buf),
                    "laplacian_spectrum" => GraphInvariants.LaplacianSpectrum(g, buf),
                    "signless_laplacian_spectrum" => GraphInvariants.SignlessLaplacianSpectrum(g, buf),
                    _ => GraphInvariants.NormalizedLaplacianSpectrum(g, buf),
                };
                got = buf.Take(c).ToArray();
            }
            bool ok = got.Length == want.Length;
            for (int i = 0; ok && i < got.Length; i++) { ok = Math.Abs(got[i] - want[i]) <= k * eps * scale; }
            Check(ok, $"{file} {r[0]} {r[1]}");
        }
    }

    private static void Errors()
    {
        RiceMathException e = Assert<RiceMathException>(() => GraphInvariants.GraphEmpty(33));
        Check(e.Kind == ErrorKind.InvalidInput, "graph_empty(33) kind " + e.Kind);
        Check(e.Message.Length > 0 && (e.Field.Length > 0 || e.Reason.Length > 0 || e.ArgumentPosition is not null), "error has fields");
        Console.WriteLine("error example: " + e.Message);
        Assert<RiceMathException>(() => GraphInvariants.GraphEmpty(-1));
        Assert<RiceMathException>(() => GraphInvariants.GraphFromEdges(3, new[] { 0, 5 }));
        Assert<RiceMathException>(() => GraphInvariants.GraphFromEdges(3, new[] { 0 }));
        Assert<RiceMathException>(() => GraphInvariants.AdjacencySpectrum(GraphInvariants.GraphPath(5), new double[2]));
        Check(GraphInvariants.Version().Length > 0, "version");
        Check(GraphInvariants.MaximumMatching(GraphInvariants.GraphPath(4)).Length == 2, "maximum matching of P4");
        Check(GraphInvariants.IsBipartite(GraphInvariants.GraphCycle(4)), "C4 bipartite");
    }

    private static T Assert<T>(Action a) where T : Exception
    {
        try { a(); }
        catch (T e) { checks++; return e; }
        failures++;
        Console.Error.WriteLine("FAIL: expected " + typeof(T).Name);
        return null!;
    }

    private static void Threads()
    {
        Graph g = GraphInvariants.GraphPetersen();
        var bad = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 200; i++)
            {
                try
                {
                    if (GraphInvariants.Diameter(g) != 2 || GraphInvariants.SpanningTreeCount(g) != 2000 || GraphInvariants.ChromaticNumber(g) != 3)
                    {
                        lock (bad) { bad.Add("wrong value"); }
                    }
                    var buf = new double[10];
                    GraphInvariants.AdjacencySpectrum(g, buf);
                    if (Math.Abs(buf[9] - 3) > 1e-9) { lock (bad) { bad.Add("wrong spectrum"); } }
                    Assert<RiceMathException>(() => GraphInvariants.GraphEmpty(99));
                }
                catch (Exception ex)
                {
                    lock (bad) { bad.Add(ex.Message); }
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad.Count == 0, "4 threads: " + string.Join("|", bad.Take(3)));
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_graphinv.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"\b(rm_graphinv_\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Check(names.Count > 100, "header functions found: " + names.Count);
        foreach (string n in names)
        {
            string s = n["rm_graphinv_".Length..];
            string method = Pascal(s.EndsWith("_f32", StringComparison.Ordinal) ? s[..^4] : s);
            bool hasMethod = typeof(GraphInvariants).GetMethods().Any(x => x.Name == method);
            bool f32Only = s.EndsWith("_f32", StringComparison.Ordinal) && !s.Contains("spectrum", StringComparison.Ordinal);
            bool listed = readme.Contains("`" + n + "`", StringComparison.Ordinal);
            Check((hasMethod && !f32Only && !s.StartsWith("error_kind", StringComparison.Ordinal)) || listed, "function without method or reason: " + n);
        }
    }

    private static int Main()
    {
        string root = Root();
        Coverage(root);
        ReplayExact(root);
        ReplaySpectra(root, "values.tsv", false);
        ReplaySpectra(root, "values_f32.tsv", true);
        Errors();
        Threads();
        Console.WriteLine($"{checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }
}
