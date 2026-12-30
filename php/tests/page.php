<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

run_test('page', static function (): void {
    $root = repo_root();
    $page = (string) file_get_contents($root . '/php/README.md');
    check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
    check(preg_match('/```php\n(.*?)```\s*```text\n(.*?)```/s', $page, $match) === 1, 'no complete example with output');
    $dir = $root . '/target/php/page';
    if (!is_dir($dir . '/vendor') && !mkdir($dir . '/vendor', 0777, true)) {
        throw new RuntimeException('cannot make ' . $dir);
    }
    // The example loads vendor/autoload.php as Composer makes it; here it loads the package folder.
    file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire " . var_export($root . '/php/src/autoload.php', true) . ";\n");
    file_put_contents($dir . '/example.php', $match[1]);
    $process = proc_open(
        [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $dir . '/example.php'],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
    );
    check(is_resource($process), 'cannot start php');
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    $code = proc_close($process);
    check($code === 0 && $err === '', "the example failed: $err");
    check($out === $match[2], "the output of the example differs from the page:\n$out");
    echo "page: example output as on the page\n";
});
