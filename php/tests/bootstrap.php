<?php

declare(strict_types=1);

// Shared by the tests: every PHP message is an error, and the check helpers.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});
require __DIR__ . '/../src/autoload.php';

function check(bool $ok, string $message): void
{
    if (!$ok) {
        throw new RuntimeException($message);
    }
}

/** Run a test body: exit with 1 and a message on a failure. */
function run_test(string $name, callable $body): never
{
    try {
        $body();
    } catch (Throwable $error) {
        fwrite(STDERR, "FAIL $name: " . get_class($error) . ': ' . $error->getMessage() . "\n");
        exit(1);
    }
    exit(0);
}

function repo_root(): string
{
    return dirname(__DIR__, 2);
}

function camel(string $name): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}
