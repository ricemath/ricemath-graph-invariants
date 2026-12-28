<?php
require __DIR__ . '/bootstrap.php';
use RiceMath\GraphInvariants\GraphInvariants as G;
run_test('smoke', function () {
    $p = G::graphPetersen();
    echo G::spanningTreeCount($p), "\n", G::girth($p), "\n", G::version(), "\n";
    echo implode(',', G::adjacencySpectrum($p)), "\n";
    echo G::errorKindName(257), ' ', G::errorKind(257)->name, "\n";
    echo count(G::maximumMatching($p)), "\n";
    echo G::labeledGraphCount(10), ' ', G::labeledGraphCount(11), "\n";
    echo count(G::chromaticPolynomial($p)->coefficients), "\n";
    try { G::graphPath(33); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
});
