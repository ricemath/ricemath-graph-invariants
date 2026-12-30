package com.ricemath.graphinvariants;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Tests loader precedence, jar extraction, system paths and actionable failure. */
public final class LoaderTest {
    private LoaderTest() {}

    private static String run(String property, String environment, String classPath,
            String libraryPath, boolean success) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "extraction-test-");
        var command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-cp", classPath,
                "-Djava.library.path=" + libraryPath, "-Djava.io.tmpdir=" + temporary.toAbsolutePath()));
        if (property != null) command.add("-Dricemath.graph-invariants.lib=" + property);
        command.add(LoaderTest.class.getName()); command.add(success ? "probe" : "missing");
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_GRAPH_INVARIANTS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_GRAPH_INVARIANTS_LIB", environment);
        var process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly(); throw new AssertionError("loader subprocess timeout");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((process.exitValue() == 0) != success) throw new AssertionError(command + "\n" + output);
        try (var paths = Files.list(temporary)) {
            if (paths.findAny().isPresent()) throw new AssertionError("extracted library was not removed");
        }
        Files.delete(temporary);
        return output;
    }

    private static Path bundled(Path library, String resource) throws Exception {
        Path jar = Path.of("target/java/loader-" + (resource.contains("/") ? "platform" : "root") + ".jar");
        try (var out = new JarOutputStream(Files.newOutputStream(jar));
                var paths = Files.walk(Path.of("target/java/classes"))) {
            for (Path path : paths.filter(Files::isRegularFile).sorted().toList()) {
                out.putNextEntry(new JarEntry(Path.of("target/java/classes").relativize(path).toString().replace('\\', '/')));
                Files.copy(path, out); out.closeEntry();
            }
            out.putNextEntry(new JarEntry(resource)); Files.copy(library, out); out.closeEntry();
        }
        return jar;
    }

    /** Runs loader checks in isolated JVMs.
     * @param args probe selects the child mode
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("missing")) {
                java.lang.foreign.Linker.nativeLinker();
                System.setProperty("os.arch", "unsupported");
            }
            System.out.println(GraphInvariants.version());
            if (args[0].equals("probe")) {
                try (var paths = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                    for (Path directory : paths.toList()) {
                        if (Files.getFileStore(directory).supportsFileAttributeView("posix")
                                && !Files.getPosixFilePermissions(directory).equals(
                                        java.nio.file.attribute.PosixFilePermissions.fromString("rwx------"))) {
                            throw new AssertionError("extraction directory is not private");
                        }
                    }
                }
            }
            return;
        }
        Path library = Path.of("target/release", System.mapLibraryName("ricemath_graph_invariants_capi")).toAbsolutePath();
        Path empty = Files.createDirectories(Path.of("target/java/empty"));
        String missing = empty.resolve("missing.so").toAbsolutePath().toString();
        String cp = System.getProperty("java.class.path");
        String expected = run(library.toString(), missing, cp, empty.toString(), true);
        if (!run(null, library.toString(), cp, empty.toString(), true).equals(expected)) throw new AssertionError("environment loader");
        if (!run(missing, library.toString(), cp, empty.toString(), true).equals(expected)) throw new AssertionError("environment fallback");
        if (!run(null, null, cp, library.getParent().toString(), true).equals(expected)) throw new AssertionError("system loader");
        String failure = run(missing, null, cp, empty.toString(), false);
        if (!failure.contains("ricemath.graph-invariants.lib") || !failure.contains("-unsupported")) {
            throw new AssertionError("loader diagnostic: " + failure);
        }
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch");
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        String platform = os + "-" + arch;
        for (String resource : List.of(library.getFileName().toString(),
                "native/" + platform + "/" + library.getFileName())) {
            String bundledCp = bundled(library, resource) + java.io.File.pathSeparator + "target/java/test-classes";
            if (!run(null, null, bundledCp, empty.toString(), true).equals(expected)) throw new AssertionError("jar loader");
            if (!run(library.toString(), null, bundledCp, empty.toString(), true).equals(expected)) throw new AssertionError("property before jar");
        }
        System.out.println("Java loader: property, environment, jar, system and missing library passed");
    }
}
