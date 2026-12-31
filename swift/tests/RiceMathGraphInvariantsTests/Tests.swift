import Foundation
import XCTest
import RiceMathGraphInvariants

final class RiceMathGraphInvariantsTests: XCTestCase {
    func testCoverage() throws {
        let header = try readText("capi/include/ricemath_graphinv.h")
        let table = try readText("swift/not-in-this-package.tsv")
        let page = try readText("swift/README.md")
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathGraphInvariants")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        var sources = ""
        for file in files { sources += try readText("swift/Sources/RiceMathGraphInvariants/" + file) }
        XCTAssertFalse(files.isEmpty, "no wrapper file")
        let missing = try uncovered(header: header, sources: sources, table: table)
        XCTAssertEqual(missing, [], "functions with no call and no reason: \(missing)")
        for line in table.split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertTrue(cells.count == 2 && !cells[1].isEmpty, "table line needs a reason: \(line)")
        }
        let pattern = try NSRegularExpression(pattern: "rm_graphinv_(\\w+)\\([^;]*\\);")
        let range = NSRange(header.startIndex..., in: header)
        for match in pattern.matches(in: header, range: range) {
            let name = String(header[Range(match.range(at: 1), in: header)!])
            if ["version", "error_kind", "error_kind_name"].contains(name) { continue }
            let base = name.hasSuffix("_f32") ? String(name.dropLast(4)) : name
            XCTAssertTrue(page.contains("`\(camel(base))`"), "page has no line for \(name)")
        }
    }

    func testCoverageFailsForAMissingFunction() throws {
        let header = "int32_t rm_graphinv_made_up_function(size_t n);"
        let missing = try uncovered(header: header, sources: "", table: "")
        XCTAssertEqual(missing, ["made_up_function"])
        XCTAssertThrowsError(try uncovered(header: "", sources: "", table: ""))
    }

    private func checkError(_ expected: String, _ failure: Error, _ label: String) {
        guard let error = failure as? InvariantsError else {
            return XCTFail("\(label): not an InvariantsError")
        }
        let parts = expected.split(separator: ":").map(String.init)
        XCTAssertNotEqual(expected, "-", "\(label): unexpected \(error)")
        XCTAssertEqual(error.kind, parts[0] == "NoValue" ? .noValue : .invalidInput, label)
        if parts.count > 1 { XCTAssertEqual(error.field, parts[1], label) }
        XCTAssertFalse(error.reason.isEmpty, label)
    }

    private func input(_ row: [String]) throws -> ReplayInput {
        if row[2] == "-" { return ReplayInput(graph: try graphEmpty(0), n: Int(row[3])!, number: 0) }
        return ReplayInput(graph: try parseGraph(row[2]), n: 0, number: Int(row[3]) ?? 0)
    }

    private func replayExact(_ path: String, _ seen: inout Set<String>) throws -> Int {
        var count = 0
        for row in try rows(path) {
            guard let call = exactCalls[row[0]] else { continue }
            seen.insert(row[0])
            let label = "\(path) \(row[0]) \(row[1])"
            do {
                let value = try call(try input(row))
                XCTAssertEqual(row[4], "-", "\(label): expected error \(row[4])")
                let isGraph = row[0].hasPrefix("line_graph") || row[0].hasPrefix("graph_")
                XCTAssertEqual(value, isGraph ? row[5] : row[5].replacingOccurrences(of: ",", with: ";"), label)
            } catch let failure as InvariantsError {
                checkError(row[4], failure, label)
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 0, "empty replay: \(path)")
        return count
    }

    private func replaySpectra<T: BinaryFloatingPoint & Sendable>(
        _ path: String, _ table: [String: @Sendable (Graph, Int) throws -> [T]], eps: Double,
        _ seen: inout Set<String>
    ) throws -> Int {
        var count = 0
        for row in try rows(path) {
            guard let call = table[row[0]] else { continue }
            seen.insert(row[0])
            let label = "\(path) \(row[0]) \(row[1])"
            do {
                let got = try call(try parseGraph(row[2]), Int(row[3])!)
                XCTAssertEqual(row[4], "-", "\(label): expected error")
                let want = row[5] == "-" ? [] : row[5].split(separator: ";").map { Double($0) ?? .nan }
                XCTAssertEqual(got.count, want.count, "\(label): output length")
                let bound = (Double(row[6]) ?? 0) * (Double(row[7]) ?? 0) * eps
                for (a, b) in zip(got, want) { XCTAssertLessThanOrEqual(abs(Double(a) - b), bound, label) }
            } catch let failure as InvariantsError {
                checkError(row[4], failure, label)
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 0, "empty replay: \(path)")
        return count
    }

    func testReplay() throws {
        var seen = Set<String>()
        var total = try replayExact("tests/fixtures/exact.tsv", &seen)
        total += try replaySpectra("tests/fixtures/values.tsv", doubleSpectra, eps: 0x1p-52, &seen)
        total += try replaySpectra("tests/fixtures/values_f32.tsv", floatSpectra, eps: 0x1p-23, &seen)
        let data = repositoryRoot.appendingPathComponent("tests/data")
        let names = try FileManager.default.contentsOfDirectory(atPath: data.path).sorted()
        XCTAssertFalse(names.isEmpty, "no replay data in tests/data")
        // plain_api.tsv pins Rust call text, not the replay row format.
        for name in names where name.hasSuffix(".tsv") && name != "plain_api.tsv" {
            total += try replayExact("tests/data/" + name, &seen)
        }
        for name in exactCalls.keys.sorted() where !seen.contains(name) {
            let reason = name.hasSuffix("_f32")
                ? "an exact alias, compared with the unsuffixed call in testAliasesAndBuilders"
                : "the replay files have no row for this function"
            print("no replay data for \(name): \(reason)")
        }
        print("Swift replay: \(total) rows")
        XCTAssertGreaterThan(total, 0)
    }

    func testErrors() throws {
        do {
            _ = try graphPath(33)
            XCTFail("invalid order accepted")
        } catch let error as InvariantsError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertTrue(error.code != 0 && !error.field.isEmpty && !error.reason.isEmpty)
        }
        XCTAssertThrowsError(try diameter(graphEmpty(0))) { error in
            XCTAssertEqual((error as? InvariantsError)?.kind, .noValue)
        }
        XCTAssertThrowsError(try graphFromEdges(3, [0, 1, 2]))
        XCTAssertThrowsError(try graphFromEdges(3, [0, 5]))
        XCTAssertThrowsError(try graphPath(-1))
        XCTAssertEqual(try componentCount(graphPath(4)), 1, "the process continues after errors")
    }

    func testAliasesAndBuilders() throws {
        let g = try graphComplete(4)
        var pairs = 0
        for name in exactCalls.keys.sorted() where name.hasSuffix("_f32") {
            let base = String(name.dropLast(4))
            let input = ReplayInput(graph: g, n: 4, number: 2)
            XCTAssertEqual(try exactCalls[name]!(input), try exactCalls[base]!(input), name)
            pairs += 1
        }
        XCTAssertGreaterThan(pairs, 0)
        XCTAssertEqual(try graphCycle(5).n, 5)
        XCTAssertEqual(try graphStar(5).n, 5)
        XCTAssertEqual(try graphWheel(5).n, 5)
        XCTAssertEqual(try graphHypercube(3).n, 8)
        XCTAssertEqual(try graphCompleteBipartite(2, 3).n, 5)
        XCTAssertEqual(try graphGrid(2, 3).n, 6)
        XCTAssertEqual(try graphPetersen().n, 10)
        XCTAssertNotNil(version().range(of: "^[0-9]+\\.[0-9]+\\.[0-9]+", options: .regularExpression))
        XCTAssertEqual(errorKind(257), .invalidInput)
        XCTAssertEqual(errorKind(255), .unknownError)
        XCTAssertEqual(errorKindName(2), "no_value")
        let flat = try maximumMatching(g)
        var used = Set<Int>()
        for index in stride(from: 0, to: flat.count, by: 2) {
            XCTAssertTrue(used.insert(flat[index]).inserted && used.insert(flat[index + 1]).inserted)
            XCTAssertTrue(g.hasEdge(flat[index], flat[index + 1]))
        }
        XCTAssertEqual(flat.count, 4)
        let single = try adjacencySpectrum(g, as: Float.self)
        let double = try adjacencySpectrum(g)
        XCTAssertEqual(single.count, double.count)
        for (a, b) in zip(single, double) { XCTAssertEqual(Double(a), b, accuracy: 1e-5) }
    }

    func testFourThreads() throws {
        let shared = try graphPetersen()
        let expected = try spanningTreeCount(shared)
        let spectrum = try adjacencySpectrum(shared)
        let group = DispatchGroup()
        let failures = Counter()
        for _ in 0..<4 {
            group.enter()
            let thread = Thread {
                for _ in 0..<30 {
                    let same = (try? spanningTreeCount(shared)) == expected
                    let spec = (try? adjacencySpectrum(shared)) == spectrum
                    let wrong = (try? graphPath(33)) == nil
                    if !(same && spec && wrong) { failures.add() }
                }
                group.leave()
            }
            thread.start()
        }
        XCTAssertEqual(group.wait(timeout: .now() + 20), .success, "four threads must finish")
        XCTAssertEqual(failures.value, 0)
    }
}

final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
