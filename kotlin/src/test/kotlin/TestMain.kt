import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.util.concurrent.TimeUnit

private const val PKG = "com.ricemath.graphinvariants.kotlin"
private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin/Invariants.kt"

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String {
    val out = StringBuilder()
    var upper = false
    for (ch in name) {
        if (ch == '_') upper = true else { out.append(if (upper) ch.uppercaseChar() else ch); upper = false }
    }
    return out.toString()
}

private fun wrapperMethods(): List<Method> =
    Class.forName("${PKG}.InvariantsKt").methods.filter {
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
            require(parts.size == 2 && parts[1].isNotBlank(), "a line of not-in-this-package.tsv needs a reason: $line")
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
    try { graphPathCall(33); throw AssertionError("invalid order accepted") } catch (error: InvariantsExceptionAlias) {
        require(error.kind() == KindAlias.INVALID_INPUT, "invalid order kind")
        require(error.code() != 0 && error.field().isNotEmpty() && error.reason().isNotEmpty(), "error fields")
    }
    val g = graphPathCall(4)
    val out = doubleArrayOf(123.0)
    try { call("adjacencySpectrum", g, out); throw AssertionError("short output accepted") } catch (error: InvariantsExceptionAlias) {
        require(error.set() == 0 && error.expected() == 0L && error.found() == 0L && error.index() == 0L &&
            error.field() == "out", "unset counts and field")
        require(out[0].toRawBits() == 123.0.toRawBits(), "changed output on error")
    }
    require(call("componentCount", g) == 1L, "the process must continue after errors")
    require(call("adjacencySpectrum", g) == 4, "default output array")
    println("errors passed")
}
