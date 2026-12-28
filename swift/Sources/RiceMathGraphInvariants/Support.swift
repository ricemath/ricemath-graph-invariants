import CRiceMathGraphInvariants

/// The kind of a C error.
public enum ErrorKind: Int, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5

    /// Reads the kind from a C status code; an unknown number gives `unknownError`.
    public init(code: Int32) {
        self = ErrorKind(rawValue: Int(rm_graphinv_error_kind(code))) ?? .unknownError
    }
}

/// The error that a failed call throws, with all C details.
public struct InvariantsError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let code: Int32
    public let field: String
    public let reason: String
    /// Bits that tell which of the numeric details are present (1, 2, 4, 8, 16).
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    public var description: String { "\(kind) (\(field)): \(reason)" }
}

/// A simple graph of at most 32 vertices.
public struct Graph: Sendable, Equatable {
    /// The number of vertices.
    public let n: Int
    /// One bit mask for each vertex: bit j of entry i is set when i and j are joined.
    public let adjacency: [UInt32]

    init(_ value: rm_graphinv_graph) {
        n = Int(value.n)
        var list = [UInt32]()
        withUnsafeBytes(of: value.adjacency) { raw in
            list = Array(raw.bindMemory(to: UInt32.self).prefix(Int(value.n)))
        }
        adjacency = list
    }

    var cValue: rm_graphinv_graph {
        var value = rm_graphinv_graph()
        value.n = UInt32(truncatingIfNeeded: n)
        withUnsafeMutableBytes(of: &value.adjacency) { raw in
            let words = raw.bindMemory(to: UInt32.self)
            for (index, mask) in adjacency.prefix(words.count).enumerated() { words[index] = mask }
        }
        return value
    }

    /// Tells whether vertices `u` and `v` are joined.
    public func hasEdge(_ u: Int, _ v: Int) -> Bool {
        guard u >= 0, v >= 0, u < n, v < n, v < 32 else { return false }
        return adjacency[u] & (1 << UInt32(v)) != 0
    }
}

/// A polynomial with exact coefficients, from the constant term up.
public struct Polynomial: Sendable, Equatable {
    public let coefficients: [Int128]
}

/// A Tutte polynomial with exact coefficients.
public struct Tutte: Sendable, Equatable {
    public let xDegree: Int
    public let yDegree: Int
    /// 25 values for each power of x; use `coefficient(x:y:)`.
    public let coefficients: [UInt64]

    /// The coefficient of x^i y^j.
    public func coefficient(x i: Int, y j: Int) -> UInt64 { coefficients[i * 25 + j] }
}

extension UInt128 {
    init(_ value: rm_graphinv_u128) { self = (UInt128(value.hi) << 64) | UInt128(value.lo) }
}

extension Int128 {
    init(_ value: rm_graphinv_i128) {
        self = (Int128(value.hi) << 64) | Int128(truncatingIfNeeded: value.lo)
    }
}

extension Polynomial {
    init(_ value: rm_graphinv_poly) {
        var list = [Int128]()
        withUnsafeBytes(of: value.coefficients) { raw in
            let items = raw.bindMemory(to: rm_graphinv_i128.self)
            list = items.prefix(Int(value.degree) + 1).map { Int128($0) }
        }
        coefficients = list
    }
}

extension Tutte {
    init(_ value: rm_graphinv_tutte) {
        xDegree = Int(value.x_degree)
        yDegree = Int(value.y_degree)
        var list = [UInt64]()
        withUnsafeBytes(of: value.coefficients) { raw in
            list = Array(raw.bindMemory(to: UInt64.self))
        }
        coefficients = list
    }
}

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

/// Throws an `InvariantsError` when the status code is not zero.
func check(_ code: Int32, _ detail: rm_graphinv_error_detail) throws {
    if code == 0 { return }
    throw InvariantsError(
        kind: ErrorKind(code: code), code: code, field: text(detail.field),
        reason: text(detail.reason), set: detail.set, expected: detail.expected,
        found: detail.found, index: detail.index, expectedValue: detail.expected_value,
        foundValue: detail.found_value)
}

/// Throws the error for an edge list with an odd number of entries.
func oddEdges() -> InvariantsError {
    InvariantsError(
        kind: .invalidInput, code: 257, field: "edges",
        reason: "the edge list has an odd number of entries", set: 0, expected: 0, found: 0,
        index: 0, expectedValue: 0, foundValue: 0)
}

/// The version of the C library.
public func version() -> String { String(cString: rm_graphinv_version()) }

/// The error kind of a C status code.
public func errorKind(_ code: Int32) -> ErrorKind { ErrorKind(code: code) }

/// The static name that the C library gives to the error kind of a status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_graphinv_error_kind_name(code))
}
