<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/** Read the names of the C functions from the header text. */
function header_names(string $header): array
{
    preg_match_all('/^(?:int32_t|const char \*)\s*rm_graphinv_(\w+)\(/m', $header, $found);
    return $found[1];
}

/** Read php/not-in-this-package.tsv: function, tab, reason. */
function not_in_package(string $tsv): array
{
    $names = [];
    foreach (preg_split('/\R/', $tsv) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $cells = explode("\t", $line);
        check(count($cells) === 2 && trim($cells[1]) !== '', "not-in-this-package.tsv needs a reason: $line");
        $names[$cells[0]] = $cells[1];
    }
    return $names;
}

/** Give the names that have no call in the wrapper, no line in the tsv, or no line on the page. */
function missing(array $names, string $wrapper, array $skipped, string $page): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = str_contains($wrapper, '->rm_graphinv_' . $name . '(');
        if (!$called && !isset($skipped[$name])) {
            $missing[] = $name . ' (no call and no reason)';
        }
        if (!str_contains($page, '`rm_graphinv_' . $name . '`')) {
            $missing[] = $name . ' (not on the page)';
        }
    }
    return $missing;
}

run_test('coverage', static function (): void {
    $root = repo_root();
    $names = header_names((string) file_get_contents($root . '/capi/include/ricemath_graphinv.h'));
    check($names !== [], 'no function name found in the C headers');
    foreach (glob($root . '/capi/include/*.h') ?: [] as $other) {
        foreach (header_names((string) file_get_contents($other)) as $name) {
            $names[] = $name;
        }
    }
    $names = array_values(array_unique($names));
    $wrapper = (string) file_get_contents($root . '/php/src/GraphInvariants.php');
    $skipped = not_in_package((string) file_get_contents($root . '/php/not-in-this-package.tsv'));
    $page = (string) file_get_contents($root . '/php/README.md');
    $bad = missing($names, $wrapper, $skipped, $page);
    check($bad === [], 'uncovered: ' . implode(', ', $bad));
    foreach (array_keys($skipped) as $name) {
        check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
    }
    // The test must fail and name a function that has no call, no reason and no line.
    $victim = $names[count($names) - 1];
    $broken = str_replace('->rm_graphinv_' . $victim . '(', '->removed_' . $victim . '(', $wrapper);
    $found = missing($names, $broken, $skipped, $page);
    check(count($found) === 1 && str_starts_with($found[0], $victim . ' '), 'the test does not see a missing call');
    echo 'header coverage: ' . count($names) . " functions, each called or named with a reason\n";
});
