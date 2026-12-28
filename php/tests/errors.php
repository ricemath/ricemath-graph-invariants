<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\GraphInvariants\ErrorKind;
use RiceMath\GraphInvariants\Graph;
use RiceMath\GraphInvariants\GraphInvariants as G;
use RiceMath\GraphInvariants\GraphInvariantsException;
use RiceMath\GraphInvariants\Int128;
use RiceMath\GraphInvariants\UInt128;

/** Make the decimal text of 2^$power by doubling, for a check that does not use the library. */
function power_of_two(int $power): string
{
    $digits = [1];
    for ($i = 0; $i < $power; ++$i) {
        $carry = 0;
        foreach ($digits as $k => $digit) {
            $value = $digit * 2 + $carry;
            $digits[$k] = $value % 10;
            $carry = intdiv($value, 10);
        }
        if ($carry > 0) {
            $digits[] = $carry;
        }
    }
    return implode('', array_reverse($digits));
}

function expect_error(callable $call, ErrorKind $kind, string $what): GraphInvariantsException
{
    try {
        $call();
    } catch (GraphInvariantsException $error) {
        check($error->kind === $kind, "$what: wrong kind {$error->kind->value}");
        return $error;
    }
    throw new RuntimeException("$what: no error");
}

run_test('errors', static function (): void {
    $error = expect_error(static fn () => G::graphPath(33), ErrorKind::InvalidInput, 'order 33');
    check($error->getCode() !== 0 && $error->field !== '' && $error->reason !== '', 'error fields');
    $path = G::graphPath(4);
    $error = expect_error(static fn () => G::adjacencySpectrum($path, 1), ErrorKind::InvalidInput, 'short output');
    check($error->set === 0 && $error->expected === 0 && $error->found === 0 && $error->index === 0, 'unset counts');
    check($error->field === 'out', 'field out: ' . $error->field);
    expect_error(static fn () => G::diameter(G::graphEmpty(0)), ErrorKind::NoValue, 'empty diameter');
    check(G::componentCount($path) === 1, 'the process continues after errors');
    try {
        G::graphPath(-1);
        check(false, 'negative order accepted');
    } catch (InvalidArgumentException) {
        // A negative size is refused before the call.
    }
    try {
        G::graphFromEdges(3, [0, 1, 2]);
        check(false, 'odd edge list accepted');
    } catch (InvalidArgumentException) {
        // A list of endpoints needs pairs.
    }

    // Builders and the version.
    check(G::graphCycle(5)->n === 5 && G::graphComplete(5)->n === 5 && G::graphStar(5)->n === 5, 'builders');
    check(G::graphWheel(5)->n === 5 && G::graphHypercube(3)->n === 8 && G::graphCompleteBipartite(2, 3)->n === 5, 'builders 2');
    check(G::graphGrid(2, 3)->n === 6 && G::graphEmpty(0)->n === 0, 'builders 3');
    check(preg_match('/^[0-9]+\.[0-9]+\.[0-9]+/', G::version()) === 1, 'version');
    foreach ([257, 2, 515, 4, 5, 255] as $code) {
        $kind = G::errorKind($code);
        check($kind === ErrorKind::UnknownError || G::errorKindName($code) === $kind->value, "kind name $code");
    }

    // 128-bit values: 2^64 and 2^105 as decimal text, with no help of the library for the text.
    check((string) new UInt128(0, 1) === power_of_two(64), 'UInt128 2^64');
    check((string) new Int128(0, -1) === '-' . power_of_two(64), 'Int128 -2^64');
    check((string) new Int128(-1, -1) === '-1' && (string) new UInt128(0, 0) === '0', 'Int128 -1 and zero');
    check((string) G::labeledGraphCount(15) === power_of_two(105), 'labeled graph count over 64 bits');
    expect_error(static fn () => G::labeledGraphCount(40), ErrorKind::InvalidInput, 'order above the supported range');

    // Matching: pairs are edges and no vertex occurs twice.
    $k4 = G::graphComplete(4);
    $pairs = G::maximumMatching($k4);
    $seen = [];
    for ($i = 0; $i < count($pairs); $i += 2) {
        check($k4->hasEdge($pairs[$i], $pairs[$i + 1]), 'matching has a non-edge');
        check(!isset($seen[$pairs[$i]]) && !isset($seen[$pairs[$i + 1]]), 'matching shares a vertex');
        $seen[$pairs[$i]] = $seen[$pairs[$i + 1]] = true;
    }
    check(count($pairs) === 4, 'maximum matching of K4 has 2 pairs');

    // The F32 names give the same exact result as the base names; spectra differ in type only.
    $aliases = 0;
    foreach ((new ReflectionClass(G::class))->getMethods(ReflectionMethod::IS_STATIC) as $method) {
        $name = $method->getName();
        if (!str_ends_with($name, 'F32') || !method_exists(G::class, substr($name, 0, -3))) {
            continue;
        }
        $args = [];
        foreach ($method->getParameters() as $parameter) {
            $type = (string) $parameter->getType();
            $args[] = $type === Graph::class ? $k4 : ($type === '?int' ? null : 2);
        }
        $alias = $method->invokeArgs(null, $args);
        $base = (new ReflectionMethod(G::class, substr($name, 0, -3)))->invokeArgs(null, $args);
        if (is_array($alias) && is_float($alias[0] ?? null)) {
            check(count($alias) === count($base), "length of $name");
        } else {
            check(var_export($alias, true) === var_export($base, true), "alias $name");
        }
        ++$aliases;
    }
    check($aliases > 20, 'the aliases must run');

    // Many calls, as a long running server does: results and errors stay the same.
    $petersen = G::graphPetersen();
    $expected = (string) G::spanningTreeCount($petersen);
    $spectrum = G::adjacencySpectrum($petersen);
    for ($i = 0; $i < 200; ++$i) {
        check((string) G::spanningTreeCount($petersen) === $expected, 'repeat result');
        check(G::adjacencySpectrum($petersen) === $spectrum, 'repeat spectrum bits');
        expect_error(static fn () => G::graphPath(33), ErrorKind::InvalidInput, 'repeat error');
    }
    echo "errors: fields, builders, 128-bit text, $aliases aliases and repeated calls passed\n";
});
