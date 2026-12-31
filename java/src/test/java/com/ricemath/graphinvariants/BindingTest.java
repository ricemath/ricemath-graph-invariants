package com.ricemath.graphinvariants;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Plain Java acceptance tests for header coverage, errors, replay and concurrency. */
public final class BindingTest {
    private BindingTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char ch : name.toCharArray()) {
            if (ch == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
        }
        return out.toString();
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_graphinv.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var matches = Pattern.compile("rm_graphinv_(\\w+)\\([^;]*\\);").matcher(header);
        Set<String> exports = new HashSet<>();
        Set<String> methods = new HashSet<>();
        for (Method method : GraphInvariants.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers())) methods.add(method.getName());
        }
        while (matches.find()) {
            String name = matches.group(1);
            require(exports.add(name), "duplicate export " + name);
            String method = camel(name);
            require(methods.contains(method) || page.contains("Not callable: rm_graphinv_" + name + " — "),
                    "uncovered header export: " + name);
            require(page.contains("`rm_graphinv_" + name + "`"), "undocumented export " + name);
        }
        require(exports.size() > 100, "header parse must cover the complete header");
        require(page.contains("## Install") && page.contains("## Release notes")
                && page.contains("<!-- user-page -->"), "page sections");
        System.out.println("header coverage: " + exports.size() + " exports");
    }

    private static Object invoke(String name, Object... args) throws Exception {
        for (Method method : GraphInvariants.class.getMethods()) {
            if (!method.getName().equals(camel(name)) || method.getParameterCount() != args.length) continue;
            try { return method.invoke(null, args); }
            catch (IllegalArgumentException ignored) { /* Try the other spectrum overload. */ }
            catch (InvocationTargetException error) {
                if (error.getCause() instanceof Exception cause) throw cause;
                throw error;
            }
        }
        throw new AssertionError("no Java signature for " + name);
    }

    private static GraphInvariants.Graph graph(String text) {
        String[] parts = text.split(":", -1);
        List<Long> edges = new ArrayList<>();
        if (!parts[1].isEmpty() && !parts[1].equals("-")) for (String edge : parts[1].split(",")) {
            for (String vertex : edge.split("-")) edges.add(Long.valueOf(vertex));
        }
        long[] pairs = edges.stream().mapToLong(Long::longValue).toArray();
        return GraphInvariants.graphFromEdges(Long.parseLong(parts[0]), pairs);
    }

    private static String exact(Object value) {
        if (value instanceof GraphInvariants.UInt128 wide) return wide.value().toString();
        if (value instanceof GraphInvariants.Polynomial poly) {
            return String.join(";", poly.coefficients().stream().map(Object::toString).toList());
        }
        if (value instanceof GraphInvariants.Tutte poly) {
            List<String> values = new ArrayList<>();
            values.add(Integer.toString(poly.xDegree())); values.add(Integer.toString(poly.yDegree()));
            for (int i = 0; i <= poly.xDegree(); ++i) for (int j = 0; j <= poly.yDegree(); ++j) {
                values.add(poly.coefficients().get(i * 25 + j).toString());
            }
            return String.join(";", values);
        }
        if (value instanceof GraphInvariants.Graph graph) {
            List<String> edges = new ArrayList<>();
            for (int i = 0; i < graph.n(); ++i) for (int j = i + 1; j < graph.n(); ++j) {
                if ((graph.adjacency().get(i) & (1 << j)) != 0) edges.add(i + "-" + j);
            }
            return graph.n() + ":" + String.join(",", edges);
        }
        if (value instanceof long[] pairs) return Integer.toString(pairs.length / 2);
        if (value instanceof Boolean flag) return flag ? "1" : "0";
        return value.toString();
    }

    private static void error(String expected, GraphInvariants.GraphInvariantsException error) {
        require(!expected.equals("-"), "unexpected " + error);
        String[] parts = expected.split(":");
        require(error.kind() == (parts[0].equals("NoValue") ? GraphInvariants.ErrorKind.NO_VALUE
                : GraphInvariants.ErrorKind.INVALID_INPUT), "wrong kind: " + error);
        if (parts.length > 1) require(error.field().equals(parts[1]), "wrong field: " + error);
        require(!error.reason().isEmpty() && error.getMessage().contains(error.kind().name()), "missing details");
    }

    private static int replay(Path path, boolean floating, boolean f32) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(path)) {
            if (line.isBlank() || line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] row = line.split("\t", -1);
            // Extension tables include core operations that the C header does not export.
            boolean exposed = java.util.Arrays.stream(GraphInvariants.class.getMethods())
                    .anyMatch(method -> method.getName().equals(camel(row[0])));
            if (!exposed) continue;
            Object[] args;
            if (row[2].equals("-")) args = new Object[]{Long.parseLong(row[3])};
            else {
                var g = graph(row[2]);
                if (floating) args = new Object[]{g, f32 ? new float[Integer.parseInt(row[3])]
                        : new double[Integer.parseInt(row[3])]};
                else if (!row[3].equals("-")) args = new Object[]{g, Long.parseLong(row[3])};
                else if (row[0].equals("maximum_matching")) args = new Object[]{g, new long[2 * g.n()]};
                else args = new Object[]{g};
            }
            try {
                Object value = invoke(row[0], args);
                require(row[4].equals("-"), "expected error " + row[4]);
                if (floating) {
                    int written = (Integer)value;
                    String[] want = row[5].equals("-") ? new String[0] : row[5].split(";");
                    require(written == want.length, "wrong output length");
                    double bound = Double.parseDouble(row[6]) * Double.parseDouble(row[7])
                            * Math.scalb(1.0, f32 ? -23 : -52);
                    for (int i = 0; i < written; ++i) {
                        double actual = f32 ? ((float[])args[1])[i] : ((double[])args[1])[i];
                        require(Math.abs(actual - Double.parseDouble(want[i])) <= bound, "spectrum tolerance");
                    }
                } else require(exact(value).equals(value instanceof GraphInvariants.Graph ? row[5] : row[5].replace(',', ';')), exact(value) + " != " + row[5]);
            } catch (GraphInvariants.GraphInvariantsException failure) {
                error(row[4], failure);
            } catch (AssertionError failure) {
                throw new AssertionError(path + " " + row[0] + " " + row[1] + ": " + failure.getMessage(), failure);
            }
            ++count;
        }
        require(count > 0, "empty replay: " + path);
        return count;
    }

    private static void errors() {
        try { GraphInvariants.graphPath(33); throw new AssertionError("invalid order accepted"); }
        catch (GraphInvariants.GraphInvariantsException error) {
            require(error.kind() == GraphInvariants.ErrorKind.INVALID_INPUT, "invalid order kind");
            require(error.code() != 0 && !error.field().isEmpty() && !error.reason().isEmpty(), "error fields");
        }
        var g = GraphInvariants.graphPath(4);
        double[] out = {123.0};
        try { GraphInvariants.adjacencySpectrum(g, out); throw new AssertionError("short output accepted"); }
        catch (GraphInvariants.GraphInvariantsException error) {
            require(error.set() == 0 && error.expected() == 0 && error.found() == 0
                    && error.index() == 0 && error.field().equals("out"), "unset counts and field");
            require(Double.doubleToLongBits(out[0]) == Double.doubleToLongBits(123.0), "changed output on error");
        }
        require(GraphInvariants.componentCount(g) == 1, "process must continue after errors");
    }

    private static void aliasesAndBuilders() throws Exception {
        var g = GraphInvariants.graphComplete(4);
        int aliases = 0;
        for (Method method : GraphInvariants.class.getMethods()) {
            if (!method.getName().endsWith("F32")) continue;
            String base = method.getName().substring(0, method.getName().length() - 3);
            Object[] inputs = new Object[method.getParameterCount()];
            for (int i = 0; i < inputs.length; ++i) {
                Class<?> type = method.getParameterTypes()[i];
                inputs[i] = type == GraphInvariants.Graph.class ? g
                        : type == float[].class ? new float[g.n()]
                        : type == long[].class ? new long[2 * g.n()] : Long.valueOf(2);
            }
            Object alias = method.invoke(null, inputs);
            Object original = GraphInvariants.class.getMethod(base, method.getParameterTypes()).invoke(null, inputs);
            require(exact(alias).equals(exact(original)), "f32 alias " + base);
            ++aliases;
        }
        require(aliases > 20, "all exact and floating aliases must run");
        require(GraphInvariants.graphEmpty(0).n() == 0, "empty builder");
        require(GraphInvariants.graphCycle(5).n() == 5, "cycle builder");
        require(GraphInvariants.graphComplete(5).n() == 5, "complete builder");
        require(GraphInvariants.graphStar(5).n() == 5, "star builder");
        require(GraphInvariants.graphWheel(5).n() == 5, "wheel builder");
        require(GraphInvariants.graphHypercube(3).n() == 8, "hypercube builder");
        require(GraphInvariants.graphCompleteBipartite(2, 3).n() == 5, "bipartite builder");
        require(GraphInvariants.graphGrid(2, 3).n() == 6, "grid builder");
        require(GraphInvariants.version().matches("[0-9]+\\.[0-9]+\\.[0-9]+.*"), "version");
        for (int code : new int[]{0, 257, 2, 515, 4, 5, 255}) {
            var kind = GraphInvariants.errorKind(code);
            require(kind == GraphInvariants.ErrorKind.UNKNOWN_ERROR ||
                    GraphInvariants.errorKindName(code).equals(kind.name().toLowerCase(java.util.Locale.ROOT)), "kind name");
        }
        try { g.adjacency().set(0, 0); throw new AssertionError("mutable graph"); }
        catch (UnsupportedOperationException expected) { /* Immutable records can be shared. */ }
        long[] pairs = GraphInvariants.maximumMatching(g, new long[2 * g.n()]);
        Set<Long> vertices = new HashSet<>();
        for (int i = 0; i < pairs.length; i += 2) {
            require(vertices.add(pairs[i]) && vertices.add(pairs[i + 1]), "shared matching endpoint");
            require((g.adjacency().get((int)pairs[i]) & (1 << pairs[i + 1])) != 0, "matching non-edge");
        }
        double[] tail = new double[g.n() + 1]; tail[g.n()] = 123.0;
        GraphInvariants.adjacencySpectrum(g, tail);
        require(Double.doubleToLongBits(tail[g.n()]) == Double.doubleToLongBits(123.0), "spectrum tail");
        System.out.println("aliases and builders passed: " + aliases + " aliases");
    }

    private static void threads() throws Exception {
        var shared = GraphInvariants.graphPetersen();
        var expected = GraphInvariants.spanningTreeCount(shared);
        var start = new java.util.concurrent.CountDownLatch(4);
        double[] expectedSpectrum = new double[shared.n()];
        GraphInvariants.adjacencySpectrum(shared, expectedSpectrum);
        var pool = Executors.newFixedThreadPool(4);
        try {
            var tasks = new ArrayList<java.util.concurrent.Callable<Boolean>>();
            for (int thread = 0; thread < 4; ++thread) tasks.add(() -> {
                var graph = shared;
                start.countDown();
                require(start.await(5, TimeUnit.SECONDS), "all four threads must start");
                for (int i = 0; i < 30; ++i) {
                    require(GraphInvariants.spanningTreeCount(graph).equals(expected), "thread result");
                    double[] a = new double[10];
                    float[] b = new float[10];
                    require(GraphInvariants.adjacencySpectrum(graph, a) == 10, "thread f64");
                    require(GraphInvariants.adjacencySpectrum(graph, b) == 10, "thread f32");
                    require(java.util.Arrays.equals(a, expectedSpectrum), "shared-graph spectrum bits");
                    errors();
                }
                return Boolean.TRUE;
            });
            for (var future : pool.invokeAll(tasks, 20, TimeUnit.SECONDS)) require(future.get(), "thread failure");
        } finally { pool.shutdownNow(); }
    }

    /** Runs every acceptance test.
     * @param args unused
     * @throws Exception if an acceptance test fails
     */
    public static void main(String[] args) throws Exception {
        coverage();
        errors();
        int count = replay(Path.of("tests/fixtures/exact.tsv"), false, false);
        count += replay(Path.of("tests/fixtures/values.tsv"), true, false);
        count += replay(Path.of("tests/fixtures/values_f32.tsv"), true, true);
        require(count == 1327, "all 903 exact and 424 spectrum rows must run");
        try (var paths = Files.list(Path.of("tests/data"))) {
            for (Path path : paths.sorted().toList()) {
                // plain_api.tsv pins Rust call text, not the replay row format.
                if (path.getFileName().toString().equals("plain_api.tsv")) continue;
                count += replay(path, false, false);
            }
        }
        aliasesAndBuilders();
        threads();
        System.out.println("Java replay: " + count + " rows; errors and 4 threads passed");
    }
}
