<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\GraphInvariants\Graph;
use RiceMath\GraphInvariants\GraphInvariants as G;
use RiceMath\GraphInvariants\GraphInvariantsException;
use RiceMath\GraphInvariants\Int128;
use RiceMath\GraphInvariants\Polynomial;
use RiceMath\GraphInvariants\Tutte;
use RiceMath\GraphInvariants\UInt128;

/** Make a Graph of the text n:u-v,u-v. */
function parse_graph(string $text): Graph
{
    $parts = explode(':', $text);
    $edges = [];
    if ($parts[1] !== '' && $parts[1] !== '-') {
        foreach (explode(',', $parts[1]) as $edge) {
            foreach (explode('-', $edge) as $vertex) {
                $edges[] = (int) $vertex;
            }
        }
    }
    return G::graphFromEdges((int) $parts[0], $edges);
}

/** Give the text of a result, in the form of the replay files. */
function exact(mixed $value): string
{
    if ($value instanceof UInt128 || $value instanceof Int128) {
        return (string) $value;
    }
    if ($value instanceof Polynomial) {
        return implode(';', array_map('strval', $value->coefficients));
    }
    if ($value instanceof Tutte) {
        $cells = [(string) $value->xDegree, (string) $value->yDegree];
        for ($i = 0; $i <= $value->xDegree; ++$i) {
            for ($j = 0; $j <= $value->yDegree; ++$j) {
                $cells[] = sprintf('%u', $value->coefficient($i, $j));
            }
        }
        return implode(';', $cells);
    }
    if ($value instanceof Graph) {
        $edges = [];
        for ($i = 0; $i < $value->n; ++$i) {
            for ($j = $i + 1; $j < $value->n; ++$j) {
                if ($value->hasEdge($i, $j)) {
                    $edges[] = "$i-$j";
                }
            }
        }
        return $value->n . ':' . implode(',', $edges);
    }
    if (is_array($value)) {
        return (string) intdiv(count($value), 2);
    }
    if (is_bool($value)) {
        return $value ? '1' : '0';
    }
    return (string) $value;
}

function check_error(string $expected, GraphInvariantsException $error): void
{
    check($expected !== '-', 'unexpected ' . $error->getMessage());
    $parts = explode(':', $expected);
    $kind = $parts[0] === 'NoValue' ? 'no_value' : 'invalid_input';
    check($error->kind->value === $kind, 'wrong kind: ' . $error->getMessage());
    if (isset($parts[1])) {
        check($error->field === $parts[1], 'wrong field: ' . $error->getMessage());
    }
    check($error->reason !== '', 'missing reason');
}

/** @param list<string> $paths @return list<string> */
function oracle_files(array $paths): array
{
    // Rust call pins have their own format and are checked by tests/plain_api.rs.
    return array_values(array_filter($paths, static fn (string $path): bool => basename($path) !== 'plain_api.tsv'));
}

/**
 * Replay one file. Give the number of rows; add each replayed method to $seen.
 *
 * @param array<string, true> $seen
 */
function replay(string $path, bool $floating, bool $single, array &$seen): int
{
    $count = 0;
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (trim($line) === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $row = explode("\t", $line);
        $method = camel($row[0]) . ($single ? 'F32' : '');
        // The tables include core operations that the C header does not export.
        if (!method_exists(G::class, $method)) {
            continue;
        }
        if ($row[2] === '-') {
            $args = [(int) $row[3]];
        } else {
            $g = parse_graph($row[2]);
            $args = $floating ? [$g, (int) $row[3]] : ($row[3] !== '-' ? [$g, (int) $row[3]] : [$g]);
        }
        // An exact function has an F32 name with the same result: replay both names.
        $variants = [$method];
        if (!$floating && method_exists(G::class, $method . 'F32')) {
            $variants[] = $method . 'F32';
        }
        foreach ($variants as $method) {
            try {
                $value = G::$method(...$args);
                check($row[4] === '-', "$path {$row[0]} {$row[1]}: expected the error {$row[4]}");
                if ($floating) {
                    $want = $row[5] === '-' ? [] : explode(';', $row[5]);
                    check(count($value) === count($want), "$path {$row[0]} {$row[1]}: wrong output length");
                    $bound = (float) $row[6] * (float) $row[7] * ($single ? 2.0 ** -23 : 2.0 ** -52);
                    foreach ($value as $i => $actual) {
                        check(abs($actual - (float) $want[$i]) <= $bound, "$path {$row[0]} {$row[1]}: spectrum tolerance");
                    }
                } else {
                    $want = $value instanceof Graph ? $row[5] : str_replace(',', ';', $row[5]);
                    check(exact($value) === $want, "$path {$row[0]} {$row[1]}: " . exact($value) . " != {$row[5]}");
                }
            } catch (GraphInvariantsException $failure) {
                check_error($row[4], $failure);
            }
            $seen[$method] = true;
        }
        ++$count;
    }
    check($count > 0, "empty replay: $path");
    return $count;
}

run_test('replay', static function (): void {
    $root = repo_root();
    $seen = [];
    $count = replay($root . '/tests/fixtures/exact.tsv', false, false, $seen);
    $double = replay($root . '/tests/fixtures/values.tsv', true, false, $seen);
    $single = replay($root . '/tests/fixtures/values_f32.tsv', true, true, $seen);
    $more = 0;
    check(
        oracle_files(['tests/data/plain_api.tsv', 'tests/data/extensions.tsv', 'tests/data/malformed.tsv'])
            === ['tests/data/extensions.tsv', 'tests/data/malformed.tsv'],
        'oracle discovery must exclude only Rust call pins and retain every oracle table for validation'
    );
    foreach (oracle_files(glob($root . '/tests/data/*.tsv') ?: []) as $path) {
        $more += replay($path, false, false, $seen);
    }
    // Name each method with no replay data; this is not a failure.
    $none = [];
    foreach (get_class_methods(G::class) as $method) {
        if (!isset($seen[$method])) {
            $none[] = $method;
        }
    }
    sort($none);
    foreach ($none as $method) {
        echo "no replay data: $method: no row for it in the replay files (tested by errors.php or the page)\n";
    }
    echo 'PHP replay: ' . ($count + $more) . " exact rows, $double f64 and $single f32 spectrum rows passed\n";
});
