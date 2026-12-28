import RiceMathGraphInvariants

do {
    let graph = try graphPetersen()
    print("spanningTreeCount: \(try spanningTreeCount(graph))")
    print("chromaticNumber: \(try chromaticNumber(graph))")
    print("girth: \(try girth(graph))")
    _ = try diameter(try graphEmpty(0))
} catch let error as InvariantsError {
    print("diameter(empty): \(error.kind) \(error.reason)")
}
