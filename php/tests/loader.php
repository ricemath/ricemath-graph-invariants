<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\GraphInvariants\ErrorKind;
use RiceMath\GraphInvariants\GraphInvariantsException;
use RiceMath\GraphInvariants\Loader;

run_test('loader', static function (): void {
    $real = getenv(Loader::ENV);
    check(is_string($real) && is_file($real), 'the test needs ' . Loader::ENV . ' to name the built library');
    // Order: the environment variable, then php/lib/, then the system search.
    putenv(Loader::ENV . '=/nonexistent/place/' . Loader::fileName());
    $order = Loader::candidates('/bundled');
    check($order[0] === '/nonexistent/place/' . Loader::fileName(), 'the environment variable is first');
    check($order[1] === '/bundled/' . Loader::fileName(), 'the folder php/lib/ is second');
    check($order[2] === Loader::fileName(), 'the system search is last');
    check(str_ends_with(dirname(__DIR__) . '/lib', 'php/lib'), 'the default folder is php/lib');
    putenv(Loader::ENV);
    check(count(Loader::candidates()) === 2, 'with no variable there are two places');
    // A failure names each place that was tried.
    try {
        Loader::load(['/nonexistent/one.so', '/nonexistent/two.so']);
        check(false, 'a missing library was accepted');
    } catch (GraphInvariantsException $error) {
        check($error->kind === ErrorKind::Load, 'the kind is Load');
        check(str_contains($error->reason, '/nonexistent/one.so') && str_contains($error->reason, '/nonexistent/two.so'),
            'the error names what was tried: ' . $error->reason);
        check(str_contains($error->reason, Loader::ENV), 'the error names the variable');
    }
    // The first good place wins, even after a bad one.
    $ffi = Loader::load(['/nonexistent/one.so', $real]);
    check($ffi instanceof FFI, 'the library loads');
    echo "loader: order, error text and load passed\n";
});
