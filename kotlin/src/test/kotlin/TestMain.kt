import com.ricemath.graphinvariants.kotlin.ErrorKind
import com.ricemath.graphinvariants.kotlin.Graph
import com.ricemath.graphinvariants.kotlin.InvariantsException
import com.ricemath.graphinvariants.kotlin.Polynomial
import com.ricemath.graphinvariants.kotlin.Tutte
import com.ricemath.graphinvariants.kotlin.UInt128
import com.ricemath.graphinvariants.kotlin.adjacencySpectrum
import com.ricemath.graphinvariants.kotlin.componentCount
import com.ricemath.graphinvariants.kotlin.graphPath
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.util.concurrent.TimeUnit
import kotlin.math.abs

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin/Invariants.kt"

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String {
    val out = StringBuilder()
    var upper = false
    for (ch in name) {
        if (ch == '_') {
            upper = true
        } else {
            out.append(if (upper) ch.uppercaseChar() else ch)
            upper = false
        }
    }
    return out.toString()
}

private fun wrapperMethods(): List<Method> =
    Class.forName("com.ricemath.graphinvariants.kotlin.InvariantsKt").methods.filter {
        Modifier.isStatic(it.modifiers) && !it.name.contains("$")
    }

/** Give the header functions that have no wrapper call and no line in the reason table. */
private fun uncovered(names: List<String>, wrapperText: String, reasons: Set<String>): List<String> =
    names.filter { !wrapperText.contains("GraphInvariants.${camel(it)}(") && it !in reasons }

private fun headerNames(): List<String> {
    val header = File("capi/include/ricemath_graphinv.h").readText()
    return Regex("rm_graphinv_(\\w+)\\([^;]*\\);").findAll(header).map { it.groupValues[1] }.toList()
}

private fun coverage() {
    val names = headerNames()
    require(names.isNotEmpty(), "no function name found in the C headers")
    require(names.toSet().size == names.size, "duplicate export in the C headers")
    val reasons = File("kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .map { line ->
            val parts = line.split("\t")
            require(parts.size == 2 && parts[1].isNotBlank(), "a line needs a reason: $line")
            parts[0].removePrefix("rm_graphinv_")
        }.toSet()
    val text = File(WRAPPER).readText()
    val missing = uncovered(names, text, reasons)
    require(missing.isEmpty(), "no Kotlin call and no reason for: ${missing.joinToString()}")
    // The check must fail and name a function that has neither a call nor a reason.
    val probe = uncovered(names + "no_such_function", text, reasons)
    require(probe == listOf("no_such_function"), "the coverage check does not name a missing function")
    println("header coverage: ${names.size} functions, ${reasons.size} with a reason")
}

private fun errors() {
    try {
        graphPath(33)
        throw AssertionError("invalid order accepted")
    } catch (error: InvariantsException) {
        require(error.kind() == ErrorKind.INVALID_INPUT, "invalid order kind")
        require(error.code() != 0 && error.field().isNotEmpty() && error.reason().isNotEmpty(), "error fields")
    }
    val g = graphPath(4)
    val out = doubleArrayOf(123.0)
    try {
        adjacencySpectrum(g, out = out)
        throw AssertionError("short output accepted")
    } catch (error: InvariantsException) {
        require(
            error.set() == 0 && error.expected() == 0L && error.found() == 0L && error.index() == 0L &&
                error.field() == "out",
            "unset counts and field",
        )
        require(out[0].toRawBits() == 123.0.toRawBits(), "changed output on error")
    }
    require(componentCount(g) == 1L, "the process must continue after errors")
    require(adjacencySpectrum(g) == 4, "default output array")
    println("errors passed")
}

private fun graph(text: String): Graph {
    val parts = text.split(":")
    val edges = ArrayList<Long>()
    if (parts[1].isNotEmpty() && parts[1] != "-") {
        for (edge in parts[1].split(",")) for (v in edge.split("-")) edges.add(v.toLong())
    }
    return com.ricemath.graphinvariants.kotlin.graphFromEdges(parts[0].toLong(), edges.toLongArray())
}

private fun exact(value: Any): String = when (value) {
    is UInt128 -> value.value().toString()
    is Polynomial -> value.coefficients().joinToString(";")
    is Tutte -> {
        val values = arrayListOf(value.xDegree().toString(), value.yDegree().toString())
        for (i in 0..value.xDegree()) for (j in 0..value.yDegree()) {
            values.add(value.coefficients()[i * 25 + j].toString())
        }
        values.joinToString(";")
    }
    is Graph -> {
        val edges = ArrayList<String>()
        for (i in 0 until value.n()) for (j in i + 1 until value.n()) {
            if ((value.adjacency()[i] and (1 shl j)) != 0) edges.add("$i-$j")
        }
        "${value.n()}:${edges.joinToString(",")}"
    }
    is LongArray -> (value.size / 2).toString()
    is Boolean -> if (value) "1" else "0"
    else -> value.toString()
}

private fun invoke(methods: List<Method>, name: String, args: Array<Any>): Any {
    for (method in methods) {
        if (method.name != camel(name) || method.parameterCount != args.size) continue
        try {
            return method.invoke(null, *args)
        } catch (ignored: IllegalArgumentException) {
            // Try the other spectrum overload.
        } catch (error: InvocationTargetException) {
            throw error.cause ?: error
        }
    }
    throw AssertionError("no Kotlin signature for $name")
}

private fun checkError(expected: String, error: InvariantsException) {
    require(expected != "-", "unexpected $error")
    val parts = expected.split(":")
    val kind = if (parts[0] == "NoValue") ErrorKind.NO_VALUE else ErrorKind.INVALID_INPUT
    require(error.kind() == kind, "wrong kind: $error")
    if (parts.size > 1) require(error.field() == parts[1], "wrong field: $error")
    require(error.reason().isNotEmpty() && error.message!!.contains(error.kind().name), "missing details")
}

private fun arguments(row: List<String>, floating: Boolean, f32: Boolean): Array<Any> {
    if (row[2] == "-") return arrayOf(row[3].toLong())
    val g = graph(row[2])
    return when {
        floating -> arrayOf(g, if (f32) FloatArray(row[3].toInt()) else DoubleArray(row[3].toInt()))
        row[3] != "-" -> arrayOf(g, row[3].toLong())
        row[0] == "maximum_matching" -> arrayOf(g, LongArray(2 * g.n()))
        else -> arrayOf(g)
    }
}

private fun compareSpectrum(row: List<String>, args: Array<Any>, written: Int, f32: Boolean) {
    val want = if (row[5] == "-") emptyList() else row[5].split(";")
    require(written == want.size, "wrong output length")
    val bound = row[6].toDouble() * row[7].toDouble() * Math.scalb(1.0, if (f32) -23 else -52)
    for (i in 0 until written) {
        val actual = if (f32) (args[1] as FloatArray)[i].toDouble() else (args[1] as DoubleArray)[i]
        require(abs(actual - want[i].toDouble()) <= bound, "spectrum tolerance")
    }
}

private fun replay(path: String, floating: Boolean, f32: Boolean, seen: MutableSet<String>): Int {
    val methods = wrapperMethods()
    var count = 0
    for (line in File(path).readLines()) {
        if (line.isBlank() || line.startsWith("#") || line.startsWith("function\t")) continue
        val row = line.split("\t")
        // Extension tables include core operations that the C header does not export.
        if (methods.none { it.name == camel(row[0]) }) continue
        val args = arguments(row, floating, f32)
        try {
            val value = invoke(methods, row[0], args)
            require(row[4] == "-", "expected error ${row[4]}")
            if (floating) {
                compareSpectrum(row, args, value as Int, f32)
            } else {
                val want = if (value is Graph) row[5] else row[5].replace(',', ';')
                require(exact(value) == want, "${exact(value)} != ${row[5]}")
            }
        } catch (failure: InvariantsException) {
            checkError(row[4], failure)
        } catch (failure: AssertionError) {
            throw AssertionError("$path ${row[0]} ${row[1]}: ${failure.message}", failure)
        }
        seen.add(camel(row[0]))
        count++
    }
    require(count > 0, "empty replay: $path")
    return count
}

private fun replayAll() {
    val seen = HashSet<String>()
    var count = replay("tests/fixtures/exact.tsv", floating = false, f32 = false, seen = seen)
    count += replay("tests/fixtures/values.tsv", floating = true, f32 = false, seen = seen)
    count += replay("tests/fixtures/values_f32.tsv", floating = true, f32 = true, seen = seen)
    // plain_api.tsv pins Rust call text, not the replay row format.
    for (file in File("tests/data").listFiles()!!.filter { it.name != "plain_api.tsv" }.sortedBy { it.name }) {
        count += replay(file.path, floating = false, f32 = false, seen = seen)
    }
    for (name in wrapperMethods().map { it.name }.toSortedSet()) {
        if (name !in seen) println("no replay data: $name (no row for this function in the replay tables)")
    }
    println("Kotlin replay: $count rows passed")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    val block = Regex("```kotlin\\n(.*?)```\\s*```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
        ?: throw AssertionError("missing complete example and output")
    val dir = File("target/kotlin/page-example").apply { mkdirs() }
    val source = File(dir, "Example.kt").apply { writeText(block.groupValues[1]) }
    val classpath = System.getProperty("kotlin.gate.classpath")
    val kotlinc = System.getProperty("kotlin.gate.kotlinc")
    val build = ProcessBuilder(
        kotlinc, "-Werror", "-jvm-target", "22", "-cp", classpath, "-d", dir.path, source.path,
    ).inheritIO().start()
    require(build.waitFor(300, TimeUnit.SECONDS) && build.exitValue() == 0, "page example did not compile")
    val java = File(System.getProperty("java.home"), "bin/java").path
    val library = System.getProperty("ricemath.graph-invariants.lib")
    val run = ProcessBuilder(
        java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.graph-invariants.lib=$library",
        "-cp", classpath + File.pathSeparator + dir.path, "ExampleKt",
    ).redirectErrorStream(true).start()
    require(run.waitFor(30, TimeUnit.SECONDS), "page example timeout")
    val actual = String(run.inputStream.readAllBytes()).replace("\r\n", "\n")
    require(run.exitValue() == 0 && actual == block.groupValues[2], "page output: $actual")
    println("Kotlin page: example and error output passed")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replayAll()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
