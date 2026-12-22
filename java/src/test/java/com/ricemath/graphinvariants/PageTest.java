package com.ricemath.graphinvariants;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compiles and runs the complete Java example printed on the user page. */
public final class PageTest {
    private PageTest() {}
    /** Checks the example against its printed output.
     * @param args unused
     * @throws Exception if compilation, execution or output comparison fails
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var blocks = Pattern.compile("```java\\n(.*?)```\\s*```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!blocks.find()) throw new AssertionError("missing complete example and output");
        Path directory = Files.createDirectories(Path.of("target/java/page-example"));
        Path source = directory.resolve("Example.java");
        Files.writeString(source, blocks.group(1));
        int code = ToolProvider.getSystemJavaCompiler().run(null, null, null, "--release", "22", "-Xlint:all", "-Werror",
                "-cp", "target/java/classes", "-d", directory.toString(), source.toString());
        if (code != 0) throw new AssertionError("page example did not compile");
        var process = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-Dricemath.graph-invariants.lib="
                        + Path.of("target/release", System.mapLibraryName("ricemath_graph_invariants_capi")).toAbsolutePath(),
                "-cp", "target/java/classes" + java.io.File.pathSeparator + directory, "Example")
                .redirectErrorStream(true).start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly(); throw new AssertionError("page example timeout");
        }
        String actual = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
        if (process.exitValue() != 0 || !actual.equals(blocks.group(2))) throw new AssertionError("page output: " + actual);
        System.out.println("Java page: example and error output passed");
    }
}
