package com.ricemath.graphinvariants;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;

/**
 * Exact invariants and floating spectra of simple undirected graphs of at most 32 vertices.
 * Uses the C library through Java 22 FFM. Each call owns a confined arena; returned records
 * contain Java values only. Immutable graph values can be shared between threads.
 * Native access must be enabled with {@code --enable-native-access=ALL-UNNAMED}.
 */
public final class GraphInvariants {
    private GraphInvariants() {}
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final Map<String, MethodHandle> HANDLES = handles();

    /** The C error kind, independent of argument position. */
    public enum ErrorKind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No representable or defined result. */ NO_VALUE,
        /** A required pointer is null. */ NULL_POINTER,
        /** A Rust panic was caught by C. */ PANIC,
        /** An error unknown to this ABI. */ UNKNOWN_ERROR;
        private static ErrorKind of(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /**
     * A detached copy of all C error detail fields. Numeric fields are valid only when
     * their bit in {@code set} is present: expected=1, found=2, index=4,
     * expectedValue=8 and foundValue=16. Unsigned counts use raw long bits.
     */
    public static final class GraphInvariantsException extends RuntimeException {
        private static final long serialVersionUID = 1L;
        /** Encoded C diagnostic. */
        private final int code;
        /** Numeric presence bits. */
        private final int set;
        /** Expected count bits. */
        private final long expected;
        /** Found count bits. */
        private final long found;
        /** Index bits. */
        private final long index;
        /** Expected floating value. */
        private final double expectedValue;
        /** Found floating value. */
        private final double foundValue;
        /** Core input name. */
        private final String field;
        /** C explanation. */
        private final String reason;
        private GraphInvariantsException(MemorySegment detail) {
            super(ErrorKind.of(detail.get(I, 0)) + ": " + detail.getString(48) + ": " + detail.getString(80));
            code = detail.get(I, 0); set = detail.get(I, 4);
            expected = detail.get(L, 8); found = detail.get(L, 16); index = detail.get(L, 24);
            expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
            foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
            field = detail.getString(48); reason = detail.getString(80);
        }
        /** Returns the error kind.
         * @return error kind */
        public ErrorKind kind() { return ErrorKind.of(code); }
        /** Returns the encoded C error and argument position.
         * @return encoded error */
        public int code() { return code; }
        /** Returns the numeric presence bits.
         * @return bit mask */
        public int set() { return set; }
        /** Returns the expected count when bit 1 is set.
         * @return unsigned count bits */
        public long expected() { return expected; }
        /** Returns the found count when bit 2 is set.
         * @return unsigned count bits */
        public long found() { return found; }
        /** Returns the index when bit 4 is set.
         * @return unsigned index bits */
        public long index() { return index; }
        /** Returns the expected value when bit 8 is set.
         * @return expected value */
        public double expectedValue() { return expectedValue; }
        /** Returns the found value when bit 16 is set.
         * @return found value */
        public double foundValue() { return foundValue; }
        /** Returns the core input name.
         * @return input name, possibly empty */
        public String field() { return field; }
        /** Returns the explanation from C.
         * @return reason */
        public String reason() { return reason; }
    }

    /**
     * A simple graph represented by 32 adjacency bitsets. C validates its contents on each call.
     * @param n number of vertices
     * @param adjacency exactly 32 bitsets, one per vertex; bit j means an edge to j
     */
    public record Graph(int n, List<Integer> adjacency) {
        /** Copies the bitsets into an immutable list.
         * @param n vertex count
         * @param adjacency 32 bitsets
         */
        public Graph {
            adjacency = List.copyOf(adjacency);
            if (adjacency.size() != 32) throw new IllegalArgumentException("adjacency must hold 32 bitsets");
        }
    }

    /**
     * An unsigned 128-bit integer, in C word order.
     * @param lo low 64 raw bits
     * @param hi high 64 raw bits
     */
    public record UInt128(long lo, long hi) {
        /** Returns the exact unsigned value.
         * @return nonnegative integer */
        public BigInteger value() { return unsigned(hi).shiftLeft(64).add(unsigned(lo)); }
    }

    /**
     * A signed 128-bit integer, in C word order.
     * @param lo low 64 raw bits
     * @param hi signed high word
     */
    public record Int128(long lo, long hi) {
        /** Returns the exact signed value.
         * @return integer */
        public BigInteger value() { return BigInteger.valueOf(hi).shiftLeft(64).add(unsigned(lo)); }
    }

    /**
     * Integer coefficients from the constant through the highest power.
     * @param degree highest power
     * @param coefficients degree plus one signed integers
     */
    public record Polynomial(int degree, List<BigInteger> coefficients) {
        /** Copies the coefficients.
         * @param degree highest power
         * @param coefficients coefficients from power zero
         */
        public Polynomial { coefficients = List.copyOf(coefficients); }
    }

    /**
     * Tutte coefficients in the C layout; coefficient x^i y^j is at index i*25+j.
     * @param xDegree highest x power
     * @param yDegree highest y power
     * @param coefficients all 625 unsigned coefficients
     */
    public record Tutte(int xDegree, int yDegree, List<BigInteger> coefficients) {
        /** Copies the coefficients.
         * @param xDegree highest x power
         * @param yDegree highest y power
         * @param coefficients all coefficients in C order
         */
        public Tutte { coefficients = List.copyOf(coefficients); }
    }

    private static BigInteger unsigned(long word) {
        return new BigInteger(Long.toUnsignedString(word));
    }

    // FFM requires native access for library handles and bounded static C strings.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        if (LINKER.canonicalLayouts().get("size_t").byteSize() != 8) {
            throw new UnsatisfiedLinkError("The Java binding requires a 64-bit size_t ABI");
        }
        String base = "ricemath_graph_invariants_capi";
        String filename = System.mapLibraryName(base);
        List<Throwable> errors = new ArrayList<>();
        String[] overrides = {System.getProperty("ricemath.graph-invariants.lib"),
                System.getenv("RICEMATH_GRAPH_INVARIANTS_LIB")};
        for (String override : overrides) if (override != null && !override.isBlank()) {
            try { return SymbolLookup.libraryLookup(Path.of(override).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError failure) { errors.add(failure); }
        }
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") || os.equals("darwin")
                ? "macos" : os.equals("linux") ? "linux" : os.replaceAll("[^a-z0-9]", "");
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        String platform = os + "-" + arch;
        for (String resource : List.of("/native/" + platform + "/" + filename, "/" + filename)) {
            try (InputStream input = GraphInvariants.class.getResourceAsStream(resource)) {
                if (input == null) continue;
                Path directory = Files.getFileStore(Path.of(System.getProperty("java.io.tmpdir")))
                        .supportsFileAttributeView("posix")
                        ? Files.createTempDirectory("ricemath-graphinv-",
                                java.nio.file.attribute.PosixFilePermissions.asFileAttribute(
                                        java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")))
                        : Files.createTempDirectory("ricemath-graphinv-");
                directory.toFile().deleteOnExit();
                Path extracted = directory.resolve(filename);
                extracted.toFile().deleteOnExit();
                Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                Arena lifetime = Arena.ofShared();
                try {
                    SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, lifetime);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        lifetime.close(); // Unload before deleting: Windows locks loaded DLLs.
                        try { Files.deleteIfExists(extracted); Files.deleteIfExists(directory); }
                        catch (IOException ignored) { /* deleteOnExit retries cleanup. */ }
                    }, "ricemath-native-cleanup"));
                    return lookup;
                } catch (IllegalArgumentException | UnsatisfiedLinkError failure) {
                    lifetime.close();
                    throw failure;
                }
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError failure) { errors.add(failure); }
        }
        try { System.loadLibrary(base); return SymbolLookup.loaderLookup(); }
        catch (UnsatisfiedLinkError failure) { errors.add(failure); }
        UnsatisfiedLinkError failure = new UnsatisfiedLinkError("Cannot load " + filename + " for platform " + platform
                + "; set -Dricemath.graph-invariants.lib=/absolute/path/" + filename
                + " or RICEMATH_GRAPH_INVARIANTS_LIB, pack it in the jar, or use java.library.path");
        errors.forEach(failure::addSuppressed);
        throw failure;
    }

    // FFM requires native access for library handles and bounded static C strings.
    @SuppressWarnings("restricted")
    private static MethodHandle bind(String name, java.lang.foreign.MemoryLayout result,
            java.lang.foreign.MemoryLayout... arguments) {
        return LINKER.downcallHandle(LIBRARY.find("rm_graphinv_" + name).orElseThrow(
                () -> new UnsatisfiedLinkError("C library lacks rm_graphinv_" + name)),
                FunctionDescriptor.of(result, arguments));
    }

    private static Map<String, MethodHandle> handles() {
        Map<String, MethodHandle> handles = new HashMap<>();
        handles.put("error_kind", bind("error_kind", I, I));
        handles.put("error_kind_name", bind("error_kind_name", ValueLayout.ADDRESS, I));
        handles.put("version", bind("version", ValueLayout.ADDRESS));
        handles.put("graph_empty", bind("graph_empty", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_path", bind("graph_path", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_cycle", bind("graph_cycle", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_complete", bind("graph_complete", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_star", bind("graph_star", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_wheel", bind("graph_wheel", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_hypercube", bind("graph_hypercube", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_complete_bipartite", bind("graph_complete_bipartite", I, L, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_grid", bind("graph_grid", I, L, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_petersen", bind("graph_petersen", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("graph_from_edges", bind("graph_from_edges", I, L, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("adjacency_spectrum", bind("adjacency_spectrum", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("adjacency_spectrum_f32", bind("adjacency_spectrum_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("laplacian_spectrum", bind("laplacian_spectrum", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("laplacian_spectrum_f32", bind("laplacian_spectrum_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("signless_laplacian_spectrum", bind("signless_laplacian_spectrum", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("signless_laplacian_spectrum_f32", bind("signless_laplacian_spectrum_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("normalized_laplacian_spectrum", bind("normalized_laplacian_spectrum", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("normalized_laplacian_spectrum_f32", bind("normalized_laplacian_spectrum_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("characteristic_polynomial", bind("characteristic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("laplacian_characteristic_polynomial", bind("laplacian_characteristic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("chromatic_polynomial", bind("chromatic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("matching_polynomial", bind("matching_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("independence_polynomial", bind("independence_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("clique_polynomial", bind("clique_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("tutte_polynomial", bind("tutte_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("chromatic_number", bind("chromatic_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("independence_number", bind("independence_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("clique_number", bind("clique_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("component_count", bind("component_count", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("diameter", bind("diameter", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("radius", bind("radius", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("girth", bind("girth", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("triangle_count", bind("triangle_count", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("wiener_index", bind("wiener_index", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("perfect_matching_count", bind("perfect_matching_count", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("spanning_tree_count", bind("spanning_tree_count", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_graph_count", bind("labeled_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("connected_labeled_graph_count", bind("connected_labeled_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_tree_count", bind("labeled_tree_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_graph_count", bind("unlabeled_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_tree_count", bind("unlabeled_tree_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("signless_laplacian_characteristic_polynomial", bind("signless_laplacian_characteristic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("distance_characteristic_polynomial", bind("distance_characteristic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("seidel_characteristic_polynomial", bind("seidel_characteristic_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("line_graph", bind("line_graph", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("line_graph_f32", bind("line_graph_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("chromatic_index", bind("chromatic_index", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("chromatic_index_f32", bind("chromatic_index_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("acyclic_orientation_count", bind("acyclic_orientation_count", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("acyclic_orientation_count_f32", bind("acyclic_orientation_count_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_rooted_tree_count", bind("labeled_rooted_tree_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_rooted_tree_count_f32", bind("labeled_rooted_tree_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_forest_count", bind("labeled_forest_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_forest_count_f32", bind("labeled_forest_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_rooted_tree_count", bind("unlabeled_rooted_tree_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_rooted_tree_count_f32", bind("unlabeled_rooted_tree_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_connected_graph_count", bind("unlabeled_connected_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_connected_graph_count_f32", bind("unlabeled_connected_graph_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_forest_count", bind("unlabeled_forest_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("unlabeled_forest_count_f32", bind("unlabeled_forest_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_even_graph_count", bind("labeled_even_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_even_graph_count_f32", bind("labeled_even_graph_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_bicoloured_graph_count", bind("labeled_bicoloured_graph_count", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("labeled_bicoloured_graph_count_f32", bind("labeled_bicoloured_graph_count_f32", I, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("domination_polynomial", bind("domination_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("domination_polynomial_f32", bind("domination_polynomial_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("domination_number", bind("domination_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("domination_number_f32", bind("domination_number_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("independent_domination_number", bind("independent_domination_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("independent_domination_number_f32", bind("independent_domination_number_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("vertex_cover_number", bind("vertex_cover_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("vertex_cover_number_f32", bind("vertex_cover_number_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("matching_number", bind("matching_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("matching_number_f32", bind("matching_number_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("hosoya_index", bind("hosoya_index", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("hosoya_index_f32", bind("hosoya_index_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("edge_cover_number", bind("edge_cover_number", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("edge_cover_number_f32", bind("edge_cover_number_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("center", bind("center", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("center_f32", bind("center_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("periphery", bind("periphery", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("periphery_f32", bind("periphery_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("is_bipartite", bind("is_bipartite", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("is_bipartite_f32", bind("is_bipartite_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("odd_girth", bind("odd_girth", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("odd_girth_f32", bind("odd_girth_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("hyper_wiener_index", bind("hyper_wiener_index", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("hyper_wiener_index_f32", bind("hyper_wiener_index_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("degree_distance", bind("degree_distance", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("degree_distance_f32", bind("degree_distance_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("gutman_index", bind("gutman_index", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("gutman_index_f32", bind("gutman_index_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("flow_polynomial", bind("flow_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("flow_polynomial_f32", bind("flow_polynomial_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("reliability_polynomial", bind("reliability_polynomial", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("reliability_polynomial_f32", bind("reliability_polynomial_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("eccentricity", bind("eccentricity", I, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("maximum_matching", bind("maximum_matching", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("eccentricity_f32", bind("eccentricity_f32", I, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("maximum_matching_f32", bind("maximum_matching_f32", I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, L, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("proper_colouring_count", bind("proper_colouring_count", I, ValueLayout.ADDRESS, I, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("proper_colouring_count_f32", bind("proper_colouring_count_f32", I, ValueLayout.ADDRESS, I, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("walk_count", bind("walk_count", I, ValueLayout.ADDRESS, I, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        handles.put("closed_walk_count", bind("closed_walk_count", I, ValueLayout.ADDRESS, I, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        return Map.copyOf(handles);
    }

    private static Object nativeCall(String name, Object... arguments) {
        try { return HANDLES.get(name).invokeWithArguments(arguments); }
        catch (RuntimeException | Error failure) { throw failure; }
        catch (Throwable failure) { throw new IllegalStateException("Cannot call rm_graphinv_" + name, failure); }
    }

    private static MemorySegment graph(Arena arena, Graph value) {
        MemorySegment memory = arena.allocate(132, 4);
        memory.set(I, 0, value.n());
        for (int i = 0; i < 32; ++i) memory.set(I, 4L + 4L * i, value.adjacency().get(i));
        return memory;
    }

    private static MemorySegment longs(Arena arena, long[] values) {
        MemorySegment memory = arena.allocate(Math.max(8L, 8L * values.length), 8);
        for (int i = 0; i < values.length; ++i) memory.set(L, 8L * i, values[i]);
        return memory;
    }

    private enum Shape {
        GRAPH(132, 4), POLY(536, 8), TUTTE(5008, 8), WIDE(16, 8), LONG(8, 8), INT(4, 4), BOOL(4, 4);
        private final long bytes;
        private final long alignment;
        Shape(long bytes, long alignment) { this.bytes = bytes; this.alignment = alignment; }
    }

    private static Object decode(Shape shape, MemorySegment out) {
        return switch (shape) {
            case GRAPH -> {
                List<Integer> bits = new ArrayList<>();
                for (int i = 0; i < 32; ++i) bits.add(out.get(I, 4L + 4L * i));
                yield new Graph(out.get(I, 0), bits);
            }
            case POLY -> {
                int degree = out.get(I, 0);
                List<BigInteger> coefficients = new ArrayList<>();
                for (int i = 0; i <= degree; ++i) {
                    coefficients.add(new Int128(out.get(L, 8L + 16L * i), out.get(L, 16L + 16L * i)).value());
                }
                yield new Polynomial(degree, coefficients);
            }
            case TUTTE -> {
                List<BigInteger> coefficients = new ArrayList<>();
                for (int i = 0; i < 625; ++i) coefficients.add(unsigned(out.get(L, 8L + 8L * i)));
                yield new Tutte(out.get(I, 0), out.get(I, 4), coefficients);
            }
            case WIDE -> new UInt128(out.get(L, 0), out.get(L, 8));
            case LONG -> out.get(L, 0);
            case INT -> Integer.toUnsignedLong(out.get(I, 0));
            case BOOL -> out.get(I, 0) != 0;
        };
    }

    private static Object result(String name, Shape shape, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            for (Object input : inputs) {
                Objects.requireNonNull(input);
                if (input instanceof Graph value) args.add(graph(arena, value));
                else if (input instanceof long[] values) args.add(longs(arena, values));
                else args.add(input);
            }
            MemorySegment out = arena.allocate(shape.bytes, shape.alignment);
            MemorySegment detail = arena.allocate(208, 8);
            args.add(out); args.add(detail);
            check((Integer)nativeCall(name, args.toArray()), detail);
            return decode(shape, out);
        }
    }

    private static void check(int code, MemorySegment detail) {
        if (code != 0) throw new GraphInvariantsException(detail);
    }

    private static int spectrum(String name, Graph g, Object values) {
        Objects.requireNonNull(g); Objects.requireNonNull(values);
        boolean f32 = values instanceof float[];
        int length = f32 ? ((float[])values).length : ((double[])values).length;
        int width = f32 ? 4 : 8;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(Math.max(width, (long)width * length), width);
            MemorySegment count = arena.allocate(L);
            MemorySegment detail = arena.allocate(208, 8);
            check((Integer)nativeCall(name, graph(arena, g), out, (long)length, count, detail), detail);
            int written = Math.toIntExact(count.get(L, 0));
            for (int i = 0; i < written; ++i) {
                if (f32) ((float[])values)[i] = out.get(ValueLayout.JAVA_FLOAT, 4L * i);
                else ((double[])values)[i] = out.get(ValueLayout.JAVA_DOUBLE, 8L * i);
            }
            return written;
        }
    }

    private static long[] matching(String name, Graph g, long[] values) {
        Objects.requireNonNull(g); Objects.requireNonNull(values);
        if (values.length % 2 != 0) throw new IllegalArgumentException("matching output must hold endpoint pairs");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = longs(arena, values);
            MemorySegment count = arena.allocate(L);
            MemorySegment detail = arena.allocate(208, 8);
            check((Integer)nativeCall(name, graph(arena, g), out, (long)values.length / 2, count, detail), detail);
            int written = Math.toIntExact(count.get(L, 0)) * 2;
            long[] pairs = new long[written];
            for (int i = 0; i < written; ++i) { pairs[i] = out.get(L, 8L * i); values[i] = pairs[i]; }
            return pairs;
        }
    }

    /**
     * Calls rm_graphinv_error_kind.
     * @param code encoded C error
     * @return detached Java result
     */
    public static ErrorKind errorKind(int code) {
        return ErrorKind.of((Integer)nativeCall("error_kind", code));
    }

    /**
     * Calls rm_graphinv_error_kind_name.
     * @param code encoded C error
     * @return detached Java result
     */
    // FFM requires native access for library handles and bounded static C strings.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        return ((MemorySegment)nativeCall("error_kind_name", code)).reinterpret(64).getString(0);
    }

    /**
     * Calls rm_graphinv_version.
     * @return detached Java result
     */
    // FFM requires native access for library handles and bounded static C strings.
    @SuppressWarnings("restricted")
    public static String version() {
        return ((MemorySegment)nativeCall("version")).reinterpret(256).getString(0);
    }

    /**
     * Calls rm_graphinv_graph_empty.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphEmpty(long n) {
        return (Graph)result("graph_empty", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_path.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphPath(long n) {
        return (Graph)result("graph_path", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_cycle.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphCycle(long n) {
        return (Graph)result("graph_cycle", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_complete.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphComplete(long n) {
        return (Graph)result("graph_complete", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_star.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphStar(long n) {
        return (Graph)result("graph_star", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_wheel.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphWheel(long n) {
        return (Graph)result("graph_wheel", Shape.GRAPH, n);
    }

    /**
     * Calls rm_graphinv_graph_hypercube.
     * @param d nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphHypercube(long d) {
        return (Graph)result("graph_hypercube", Shape.GRAPH, d);
    }

    /**
     * Calls rm_graphinv_graph_complete_bipartite.
     * @param a nonnegative vertex, dimension, size, colour count or walk length
     * @param b nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphCompleteBipartite(long a, long b) {
        return (Graph)result("graph_complete_bipartite", Shape.GRAPH, a, b);
    }

    /**
     * Calls rm_graphinv_graph_grid.
     * @param r nonnegative vertex, dimension, size, colour count or walk length
     * @param c nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphGrid(long r, long c) {
        return (Graph)result("graph_grid", Shape.GRAPH, r, c);
    }

    /**
     * Calls rm_graphinv_graph_petersen.
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphPetersen() {
        return (Graph)result("graph_petersen", Shape.GRAPH);
    }

    /**
     * Calls rm_graphinv_graph_from_edges.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @param edges consecutive vertex endpoint pairs
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph graphFromEdges(long n, long[] edges) {
        Objects.requireNonNull(edges);
        if (edges.length % 2 != 0) throw new IllegalArgumentException("edges must hold endpoint pairs");
        return (Graph)result("graph_from_edges", Shape.GRAPH, n, edges, (long)edges.length / 2);
    }

    /**
     * Calls rm_graphinv_adjacency_spectrum.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int adjacencySpectrum(Graph g, double[] out) {
        return spectrum("adjacency_spectrum", g, out);
    }

    /**
     * Calls rm_graphinv_adjacency_spectrum_f32.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int adjacencySpectrumF32(Graph g, float[] out) {
        return spectrum("adjacency_spectrum_f32", g, out);
    }

    /**
     * Writes the spectrum using 32-bit floating point arithmetic.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when C rejects the call
     */
    public static int adjacencySpectrum(Graph g, float[] out) { return adjacencySpectrumF32(g, out); }

    /**
     * Calls rm_graphinv_laplacian_spectrum.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int laplacianSpectrum(Graph g, double[] out) {
        return spectrum("laplacian_spectrum", g, out);
    }

    /**
     * Calls rm_graphinv_laplacian_spectrum_f32.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int laplacianSpectrumF32(Graph g, float[] out) {
        return spectrum("laplacian_spectrum_f32", g, out);
    }

    /**
     * Writes the spectrum using 32-bit floating point arithmetic.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when C rejects the call
     */
    public static int laplacianSpectrum(Graph g, float[] out) { return laplacianSpectrumF32(g, out); }

    /**
     * Calls rm_graphinv_signless_laplacian_spectrum.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int signlessLaplacianSpectrum(Graph g, double[] out) {
        return spectrum("signless_laplacian_spectrum", g, out);
    }

    /**
     * Calls rm_graphinv_signless_laplacian_spectrum_f32.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int signlessLaplacianSpectrumF32(Graph g, float[] out) {
        return spectrum("signless_laplacian_spectrum_f32", g, out);
    }

    /**
     * Writes the spectrum using 32-bit floating point arithmetic.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when C rejects the call
     */
    public static int signlessLaplacianSpectrum(Graph g, float[] out) { return signlessLaplacianSpectrumF32(g, out); }

    /**
     * Calls rm_graphinv_normalized_laplacian_spectrum.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int normalizedLaplacianSpectrum(Graph g, double[] out) {
        return spectrum("normalized_laplacian_spectrum", g, out);
    }

    /**
     * Calls rm_graphinv_normalized_laplacian_spectrum_f32.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static int normalizedLaplacianSpectrumF32(Graph g, float[] out) {
        return spectrum("normalized_laplacian_spectrum_f32", g, out);
    }

    /**
     * Writes the spectrum using 32-bit floating point arithmetic.
     * @param g graph to measure
     * @param out output array, at least the vertex count
     * @return number of eigenvalues written
     * @throws GraphInvariantsException when C rejects the call
     */
    public static int normalizedLaplacianSpectrum(Graph g, float[] out) { return normalizedLaplacianSpectrumF32(g, out); }

    /**
     * Calls rm_graphinv_characteristic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial characteristicPolynomial(Graph g) {
        return (Polynomial)result("characteristic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_laplacian_characteristic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial laplacianCharacteristicPolynomial(Graph g) {
        return (Polynomial)result("laplacian_characteristic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_chromatic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial chromaticPolynomial(Graph g) {
        return (Polynomial)result("chromatic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_matching_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial matchingPolynomial(Graph g) {
        return (Polynomial)result("matching_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_independence_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial independencePolynomial(Graph g) {
        return (Polynomial)result("independence_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_clique_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial cliquePolynomial(Graph g) {
        return (Polynomial)result("clique_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_tutte_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Tutte tuttePolynomial(Graph g) {
        return (Tutte)result("tutte_polynomial", Shape.TUTTE, g);
    }

    /**
     * Calls rm_graphinv_chromatic_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long chromaticNumber(Graph g) {
        return (Long)result("chromatic_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_independence_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long independenceNumber(Graph g) {
        return (Long)result("independence_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_clique_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long cliqueNumber(Graph g) {
        return (Long)result("clique_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_component_count.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long componentCount(Graph g) {
        return (Long)result("component_count", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_diameter.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long diameter(Graph g) {
        return (Long)result("diameter", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_radius.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long radius(Graph g) {
        return (Long)result("radius", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_girth.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long girth(Graph g) {
        return (Long)result("girth", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_triangle_count.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long triangleCount(Graph g) {
        return (Long)result("triangle_count", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_wiener_index.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long wienerIndex(Graph g) {
        return (Long)result("wiener_index", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_perfect_matching_count.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 perfectMatchingCount(Graph g) {
        return (UInt128)result("perfect_matching_count", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_spanning_tree_count.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 spanningTreeCount(Graph g) {
        return (UInt128)result("spanning_tree_count", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_labeled_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledGraphCount(long n) {
        return (UInt128)result("labeled_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_connected_labeled_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 connectedLabeledGraphCount(long n) {
        return (UInt128)result("connected_labeled_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_tree_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledTreeCount(long n) {
        return (UInt128)result("labeled_tree_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledGraphCount(long n) {
        return (UInt128)result("unlabeled_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_tree_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledTreeCount(long n) {
        return (UInt128)result("unlabeled_tree_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_signless_laplacian_characteristic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial signlessLaplacianCharacteristicPolynomial(Graph g) {
        return (Polynomial)result("signless_laplacian_characteristic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_distance_characteristic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial distanceCharacteristicPolynomial(Graph g) {
        return (Polynomial)result("distance_characteristic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_seidel_characteristic_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial seidelCharacteristicPolynomial(Graph g) {
        return (Polynomial)result("seidel_characteristic_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_line_graph.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph lineGraph(Graph g) {
        return (Graph)result("line_graph", Shape.GRAPH, g);
    }

    /**
     * Calls rm_graphinv_line_graph_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Graph lineGraphF32(Graph g) {
        return (Graph)result("line_graph_f32", Shape.GRAPH, g);
    }

    /**
     * Calls rm_graphinv_chromatic_index.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long chromaticIndex(Graph g) {
        return (Long)result("chromatic_index", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_chromatic_index_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long chromaticIndexF32(Graph g) {
        return (Long)result("chromatic_index_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_acyclic_orientation_count.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 acyclicOrientationCount(Graph g) {
        return (UInt128)result("acyclic_orientation_count", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_acyclic_orientation_count_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 acyclicOrientationCountF32(Graph g) {
        return (UInt128)result("acyclic_orientation_count_f32", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_labeled_rooted_tree_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledRootedTreeCount(long n) {
        return (UInt128)result("labeled_rooted_tree_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_rooted_tree_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledRootedTreeCountF32(long n) {
        return (UInt128)result("labeled_rooted_tree_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_forest_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledForestCount(long n) {
        return (UInt128)result("labeled_forest_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_forest_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledForestCountF32(long n) {
        return (UInt128)result("labeled_forest_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_rooted_tree_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledRootedTreeCount(long n) {
        return (UInt128)result("unlabeled_rooted_tree_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_rooted_tree_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledRootedTreeCountF32(long n) {
        return (UInt128)result("unlabeled_rooted_tree_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_connected_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledConnectedGraphCount(long n) {
        return (UInt128)result("unlabeled_connected_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_connected_graph_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledConnectedGraphCountF32(long n) {
        return (UInt128)result("unlabeled_connected_graph_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_forest_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledForestCount(long n) {
        return (UInt128)result("unlabeled_forest_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_unlabeled_forest_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 unlabeledForestCountF32(long n) {
        return (UInt128)result("unlabeled_forest_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_even_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledEvenGraphCount(long n) {
        return (UInt128)result("labeled_even_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_even_graph_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledEvenGraphCountF32(long n) {
        return (UInt128)result("labeled_even_graph_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_bicoloured_graph_count.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledBicolouredGraphCount(long n) {
        return (UInt128)result("labeled_bicoloured_graph_count", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_labeled_bicoloured_graph_count_f32.
     * @param n nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 labeledBicolouredGraphCountF32(long n) {
        return (UInt128)result("labeled_bicoloured_graph_count_f32", Shape.WIDE, n);
    }

    /**
     * Calls rm_graphinv_domination_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial dominationPolynomial(Graph g) {
        return (Polynomial)result("domination_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_domination_polynomial_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial dominationPolynomialF32(Graph g) {
        return (Polynomial)result("domination_polynomial_f32", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_domination_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long dominationNumber(Graph g) {
        return (Long)result("domination_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_domination_number_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long dominationNumberF32(Graph g) {
        return (Long)result("domination_number_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_independent_domination_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long independentDominationNumber(Graph g) {
        return (Long)result("independent_domination_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_independent_domination_number_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long independentDominationNumberF32(Graph g) {
        return (Long)result("independent_domination_number_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_vertex_cover_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long vertexCoverNumber(Graph g) {
        return (Long)result("vertex_cover_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_vertex_cover_number_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long vertexCoverNumberF32(Graph g) {
        return (Long)result("vertex_cover_number_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_matching_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long matchingNumber(Graph g) {
        return (Long)result("matching_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_matching_number_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long matchingNumberF32(Graph g) {
        return (Long)result("matching_number_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_hosoya_index.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 hosoyaIndex(Graph g) {
        return (UInt128)result("hosoya_index", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_hosoya_index_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 hosoyaIndexF32(Graph g) {
        return (UInt128)result("hosoya_index_f32", Shape.WIDE, g);
    }

    /**
     * Calls rm_graphinv_edge_cover_number.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long edgeCoverNumber(Graph g) {
        return (Long)result("edge_cover_number", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_edge_cover_number_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long edgeCoverNumberF32(Graph g) {
        return (Long)result("edge_cover_number_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_center.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long center(Graph g) {
        return (Long)result("center", Shape.INT, g);
    }

    /**
     * Calls rm_graphinv_center_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long centerF32(Graph g) {
        return (Long)result("center_f32", Shape.INT, g);
    }

    /**
     * Calls rm_graphinv_periphery.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long periphery(Graph g) {
        return (Long)result("periphery", Shape.INT, g);
    }

    /**
     * Calls rm_graphinv_periphery_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long peripheryF32(Graph g) {
        return (Long)result("periphery_f32", Shape.INT, g);
    }

    /**
     * Calls rm_graphinv_is_bipartite.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static boolean isBipartite(Graph g) {
        return (Boolean)result("is_bipartite", Shape.BOOL, g);
    }

    /**
     * Calls rm_graphinv_is_bipartite_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static boolean isBipartiteF32(Graph g) {
        return (Boolean)result("is_bipartite_f32", Shape.BOOL, g);
    }

    /**
     * Calls rm_graphinv_odd_girth.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long oddGirth(Graph g) {
        return (Long)result("odd_girth", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_odd_girth_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long oddGirthF32(Graph g) {
        return (Long)result("odd_girth_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_hyper_wiener_index.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long hyperWienerIndex(Graph g) {
        return (Long)result("hyper_wiener_index", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_hyper_wiener_index_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long hyperWienerIndexF32(Graph g) {
        return (Long)result("hyper_wiener_index_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_degree_distance.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long degreeDistance(Graph g) {
        return (Long)result("degree_distance", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_degree_distance_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long degreeDistanceF32(Graph g) {
        return (Long)result("degree_distance_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_gutman_index.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long gutmanIndex(Graph g) {
        return (Long)result("gutman_index", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_gutman_index_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long gutmanIndexF32(Graph g) {
        return (Long)result("gutman_index_f32", Shape.LONG, g);
    }

    /**
     * Calls rm_graphinv_flow_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial flowPolynomial(Graph g) {
        return (Polynomial)result("flow_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_flow_polynomial_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial flowPolynomialF32(Graph g) {
        return (Polynomial)result("flow_polynomial_f32", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_reliability_polynomial.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial reliabilityPolynomial(Graph g) {
        return (Polynomial)result("reliability_polynomial", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_reliability_polynomial_f32.
     * @param g graph to measure
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static Polynomial reliabilityPolynomialF32(Graph g) {
        return (Polynomial)result("reliability_polynomial_f32", Shape.POLY, g);
    }

    /**
     * Calls rm_graphinv_eccentricity.
     * @param g graph to measure
     * @param v nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long eccentricity(Graph g, long v) {
        return (Long)result("eccentricity", Shape.LONG, g, v);
    }

    /**
     * Calls rm_graphinv_maximum_matching.
     * @param g graph to measure
     * @param out endpoint pairs; capacity in pairs is half its length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long[] maximumMatching(Graph g, long[] out) {
        return matching("maximum_matching", g, out);
    }

    /**
     * Calls rm_graphinv_eccentricity_f32.
     * @param g graph to measure
     * @param v nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long eccentricityF32(Graph g, long v) {
        return (Long)result("eccentricity_f32", Shape.LONG, g, v);
    }

    /**
     * Calls rm_graphinv_maximum_matching_f32.
     * @param g graph to measure
     * @param out endpoint pairs; capacity in pairs is half its length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static long[] maximumMatchingF32(Graph g, long[] out) {
        return matching("maximum_matching_f32", g, out);
    }

    /**
     * Calls rm_graphinv_proper_colouring_count.
     * @param g graph to measure
     * @param k nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 properColouringCount(Graph g, long k) {
        return (UInt128)result("proper_colouring_count", Shape.WIDE, g, unsignedInt(k));
    }

    /**
     * Calls rm_graphinv_proper_colouring_count_f32.
     * @param g graph to measure
     * @param k nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 properColouringCountF32(Graph g, long k) {
        return (UInt128)result("proper_colouring_count_f32", Shape.WIDE, g, unsignedInt(k));
    }

    /**
     * Calls rm_graphinv_walk_count.
     * @param g graph to measure
     * @param k nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 walkCount(Graph g, long k) {
        return (UInt128)result("walk_count", Shape.WIDE, g, unsignedInt(k));
    }

    /**
     * Calls rm_graphinv_closed_walk_count.
     * @param g graph to measure
     * @param k nonnegative vertex, dimension, size, colour count or walk length
     * @return detached Java result
     * @throws GraphInvariantsException when the C library rejects the input or has no result
     */
    public static UInt128 closedWalkCount(Graph g, long k) {
        return (UInt128)result("closed_walk_count", Shape.WIDE, g, unsignedInt(k));
    }

    private static int unsignedInt(long value) {
        if (value < 0 || value > 0xffff_ffffL) throw new IllegalArgumentException("uint32 input must be between 0 and 4294967295");
        return (int)value;
    }
}
