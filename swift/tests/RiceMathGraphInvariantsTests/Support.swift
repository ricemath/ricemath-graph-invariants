import Foundation
import RiceMathGraphInvariants

/// The folder of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

struct TestFailure: Error, CustomStringConvertible {
    let description: String
}

/// Reads a text file of the repository; a missing file is a failure.
func readText(_ relative: String) throws -> String {
    let url = repositoryRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        throw TestFailure(description: "cannot read \(relative)")
    }
    return text
}

struct ReplayInput {
    let graph: Graph
    let n: Int
    let number: Int
}

func describe<T: BinaryInteger>(_ value: T) -> String { String(value) }
func describe(_ value: Bool) -> String { value ? "1" : "0" }
func describe(_ value: [Int]) -> String { String(value.count / 2) }
func describe(_ value: Polynomial) -> String {
    value.coefficients.map { String($0) }.joined(separator: ";")
}
func describe(_ value: Tutte) -> String {
    var items = [String(value.xDegree), String(value.yDegree)]
    for i in 0...value.xDegree {
        for j in 0...value.yDegree { items.append(String(value.coefficient(x: i, y: j))) }
    }
    return items.joined(separator: ";")
}
func describe(_ value: Graph) -> String {
    var edges = [String]()
    for i in 0..<value.n {
        for j in (i + 1)..<max(value.n, i + 1) where value.hasEdge(i, j) { edges.append("\(i)-\(j)") }
    }
    return "\(value.n):" + edges.joined(separator: ",")
}

/// Reads a graph written as `n:u-v,u-v`.
func parseGraph(_ text: String) throws -> Graph {
    let parts = text.split(separator: ":", omittingEmptySubsequences: false)
    guard parts.count == 2, let n = Int(parts[0]) else {
        throw TestFailure(description: "bad graph \(text)")
    }
    var pairs = [Int]()
    if parts[1] != "" && parts[1] != "-" {
        for edge in parts[1].split(separator: ",") {
            pairs += edge.split(separator: "-").compactMap { Int($0) }
        }
    }
    return try graphFromEdges(n, pairs)
}

/// The data rows of a replay file.
func rows(_ relative: String) throws -> [[String]] {
    try readText(relative).split(separator: "\n", omittingEmptySubsequences: true)
        .map(String.init)
        .filter { !$0.hasPrefix("#") && !$0.hasPrefix("function\t") }
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

/// Names the functions of a header that have no call and no line in the table.
func uncovered(header: String, sources: String, table: String) throws -> [String] {
    let pattern = try NSRegularExpression(pattern: "rm_graphinv_(\\w+)\\([^;]*\\);")
    let range = NSRange(header.startIndex..., in: header)
    let names = pattern.matches(in: header, range: range).compactMap { match -> String? in
        Range(match.range(at: 1), in: header).map { String(header[$0]) }
    }
    if names.isEmpty { throw TestFailure(description: "no function in the header") }
    let listed = Set(table.split(separator: "\n").filter { !$0.hasPrefix("#") }
        .compactMap { $0.split(separator: "\t").first.map(String.init) })
    return names.filter { !sources.contains("rm_graphinv_\($0)(") && !listed.contains($0) }
}

func camel(_ name: String) -> String {
    let parts = name.split(separator: "_")
    return String(parts[0]) + parts.dropFirst().map { $0.capitalized }.joined()
}
