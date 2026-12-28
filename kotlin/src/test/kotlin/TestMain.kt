import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import com.ricemath.steam.ErrorKind
import com.ricemath.steam.Measured
import com.ricemath.steam.Region
import com.ricemath.steam.SteamException
import com.ricemath.steam.UncertainResult
import com.ricemath.steam.UncertainState
import com.ricemath.steam.kotlin.region1
import com.ricemath.steam.kotlin.saturationPressure
import com.ricemath.steam.kotlin.version

private const val WRAPPER = "com.ricemath.steam.kotlin.SteamFunctions"
private val ROOT = File(System.getProperty("ricemath.steam.root", "."))

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun require(ok: Boolean, message: () -> String) {
    if (!ok) fail(message())
}

private fun text(relative: String): String = File(ROOT, relative).readText()

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun wrapperMethods(): List<Method> =
    Class.forName(WRAPPER).methods.filter { Modifier.isStatic(it.modifiers) && !it.name.contains('$') }

private fun headerFunctions(): Set<String> {
    val found = Regex("""\brm_steam_[a-z0-9_]+(?=\s*\()""")
    val names = sortedSetOf<String>()
    File(ROOT, "capi/include").listFiles { f -> f.name.endsWith(".h") }!!.forEach {
        found.findAll(it.readText()).forEach { m -> names.add(m.value) }
    }
    return names
}

private fun wrapperName(c: String): String {
    val alias = mapOf("rm_steam_call_batch" to "bulk", "rm_steam_call_batch_stats" to "bulkStats")
    alias[c]?.let { return it }
    var base = c
    for (suffix in listOf("_u", "_propagate", "_f32", "_u", "_propagate")) base = base.removeSuffix(suffix)
    return camel(base.removePrefix("rm_steam_"))
}

private fun reasons(): Map<String, String> =
    text("kotlin/not-in-this-package.tsv").lines().filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        require(cells.size == 2 && cells[1].isNotBlank()) { "bad line in not-in-this-package.tsv: $it" }
        cells[0] to cells[1]
    }

private fun coverage() {
    val wrapper = text("kotlin/src/main/kotlin/com/ricemath/steam/kotlin/Steam.kt")
    val functions = headerFunctions()
    require(functions.isNotEmpty()) { "no function found in the C headers" }
    val listed = reasons()
    var covered = 0
    for (c in functions) {
        val wrapped = wrapper.contains("JavaSteam.${wrapperName(c)}(")
        if (wrapped) {
            covered++
            require(c !in listed) { "$c has a Kotlin call and a line in not-in-this-package.tsv" }
        } else {
            require(c in listed) { "no Kotlin call and no line in not-in-this-package.tsv for $c" }
        }
    }
    for (c in listed.keys) require(c in functions) { "not-in-this-package.tsv names $c, not in the C headers" }
    println("coverage ok: $covered functions with a call, ${listed.size} listed with a reason")
}

private fun num(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun find(name: String, arity: Int, type: Class<*>): Method =
    Class.forName(WRAPPER).getMethod(name, *Array(arity) { type })

private fun replayFile(file: String, f32: Boolean, seen: MutableSet<String>): Int {
    val failures = mutableListOf<String>()
    val last = HashMap<String, DoubleArray>()
    val eps = Math.scalb(1.0, if (f32) -23 else -52)
    var rows = 0
    var errors = 0
    for (line in text("tests/fixtures/$file").lines()) {
        if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue
        val r = line.split("\t")
        val key = r[0].split(".", limit = 2)
        val args = Array<Any>(if (r[2] == "-") 1 else 2) { num(r[1 + it]).let { v -> if (f32) v.toFloat() else v } }
        val method = find(camel(key[0]), args.size, if (f32) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!!)
        seen.add(method.name)
        val at = "$file ${r[0]}${args.toList()}"
        rows++
        var got: Any? = null
        var error: SteamException? = null
        try {
            got = method.invoke(null, *args)
        } catch (e: InvocationTargetException) {
            error = e.cause as? SteamException ?: throw e
        }
        if (r[3] != "-") {
            errors++
            val want = r[3].split(":", limit = 2)
            val kind = when (want[0]) {
                "InvalidInput" -> ErrorKind.INVALID_INPUT
                "OutOfRange" -> ErrorKind.OUT_OF_RANGE
                else -> ErrorKind.NO_VALUE
            }
            if (error == null || error.kind() != kind || (want.size > 1 && want[1] != error.field())) {
                failures.add("$at: expected ${r[3]}, got ${error ?: "no error"}")
            }
            continue
        }
        if (error != null) {
            failures.add("$at: unexpected $error")
            continue
        }
        val y: Double = when {
            got is Region -> when (got) {
                Region.LIQUID -> 1.0
                Region.STEAM -> 2.0
                Region.DENSE_FLUID -> 3.0
                Region.HIGH_TEMPERATURE_STEAM -> 5.0
            }
            key.size > 1 -> (got!!.javaClass.getMethod(key[1]).invoke(got) as Number).toDouble()
            else -> (got as Number).toDouble()
        }
        val bound = num(r[6]) * eps * num(r[5])
        if (!(Math.abs(y - num(r[4])) <= bound)) failures.add("$at: route O: got $y oracle ${r[4]} bound $bound")
        if (r[7] != "-" && r[8] != "-" && !(Math.abs(y - num(r[7])) <= bound + num(r[8]))) failures.add("$at: route T")
        if (r[9] != "-") {
            val prev = last.put(r[10], doubleArrayOf(y, bound))
            val before = prev?.get(0) ?: y
            val step = if (r[9] == "up") y - before else before - y
            if (prev != null && -step > 2 * Math.max(bound, prev[1])) failures.add("$at: route P")
        }
    }
    require(rows > 5000 && errors > 100) { "too few rows: $rows $errors" }
    require(failures.isEmpty()) { "${failures.size} failed rows in $file:\n" + failures.take(20).joinToString("\n") }
    return rows
}

private fun near(a: Double, b: Double, scale: Double): Boolean =
    Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b)) + 1e-14 * (1.0 + Math.abs(scale))

private fun outputs(r: Any): List<UncertainResult> = when (r) {
    is UncertainState -> listOf(r.p, r.t, r.rho, r.v, r.u, r.h, r.s, r.cp, r.cv, r.w)
    is Array<*> -> r.map { it as UncertainResult }
    else -> listOf(r as UncertainResult)
}

private fun replayUncertain(seen: MutableSet<String>): Int {
    var rows = 0
    for (line in text("tests/data/uncertain_reference.tsv").lines()) {
        if (line.isEmpty() || line.startsWith("#")) continue
        val c = line.split("\t")
        val xs = c[1].split(",")
        val name = if (c[0] == "conductivity_background") "thermalConductivityBackground" else camel(c[0])
        val method = wrapperMethods().firstOrNull {
            it.name == name && it.parameterCount in xs.size..xs.size + 1 && it.parameterTypes[0] == Measured::class.java
        } ?: fail("no Measured function: $name/${xs.size}")
        seen.add(name)
        val args = Array<Any?>(method.parameterCount) { if (it < xs.size) Measured.exact(xs[it].toDouble()) else null }
        val result = try {
            method.invoke(null, *args)
        } catch (e: InvocationTargetException) {
            throw AssertionError("$line: ${e.cause}", e.cause)
        }
        val out = outputs(result)[c[2].toInt()]
        require(out.isAvailable) { "$line: unavailable" }
        require(near(out.value(), c[3].toDouble(), 0.0)) { "$line: value ${out.value()}" }
        val g = out.gradient()
        require(g.size == c.size - 4) { "$line: gradient length ${g.size}" }
        for (i in g.indices) {
            require(near(g[i], c[4 + i].toDouble(), out.value())) { "$line: gradient ${g[i]}, want ${c[4 + i]}" }
        }
        require(out.stdDev() == 0.0) { "$line: stdDev of exact inputs" }
        rows++
    }
    require(rows > 250) { "rows: $rows" }
    return rows
}

private fun replay() {
    val seen = sortedSetOf<String>()
    val a = replayFile("values.tsv", false, seen)
    val b = replayFile("values_f32.tsv", true, seen)
    val c = replayUncertain(seen)
    println("replay ok: $a double rows, $b float rows, $c uncertain rows")
    for (m in wrapperMethods().map { it.name }.toSortedSet()) {
        if (m !in seen) println("no replay data for $m: no row for it in the replay files of the Java tests")
    }
}

private fun caught(block: () -> Unit): SteamException {
    try {
        block()
    } catch (e: SteamException) {
        return e
    }
    fail("no exception")
}

private fun errors() {
    var e = caught { region1(p = -1.0, t = 300.0) }
    require(e.kind() == ErrorKind.INVALID_INPUT && e.field() == "p" && e.argumentPosition() == 0 && e.reason().isNotEmpty()) { "invalid input: $e" }
    e = caught { region1(p = 3.0, t = 1000.0) }
    require(e.kind() == ErrorKind.OUT_OF_RANGE && e.field() == "t" && e.argumentPosition() == 1) { "out of range: $e" }
    e = caught { region1(p = 3.0f, t = Float.NaN) }
    require(e.kind() == ErrorKind.INVALID_INPUT && e.field() == "t") { "float nan: $e" }
    e = caught { saturationPressure(t = 1.0) }
    require(e.kind() == ErrorKind.OUT_OF_RANGE) { "saturation: $e" }
    require(region1(p = 3.0, t = 300.0).rho > 900.0) { "the library still works after errors" }
    require(version().isNotEmpty()) { "version" }
    println("errors ok")
}

private fun page() {
    val page = text("kotlin/README.md")
    require(!page.contains("<!-- package: in preparation -->")) { "the page says in preparation" }
    val names = Regex("""(?m)^fun (\w+)""").findAll(
        text("kotlin/src/main/kotlin/com/ricemath/steam/kotlin/Steam.kt"),
    ).map { it.groupValues[1] }.toSortedSet()
    require(names.isNotEmpty()) { "no function in the wrapper" }
    for (n in names) require(page.contains("| `$n` |")) { "the table of the page has no line for $n" }
    require(page.contains("```kotlin\n") && page.contains("```text\n")) { "the page has no example with output" }
    require(page.contains("## Release notes")) { "no release notes" }
    println("page ok: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("unknown test: $name")
    }
}
