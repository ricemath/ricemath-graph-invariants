<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** Finds and loads the C library. */
final class Loader
{
    public const ENV = 'RICEMATH_GRAPH_INVARIANTS_LIB';

    /** Give the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_graph_invariants_capi.dylib',
            'Windows' => 'ricemath_graph_invariants_capi.dll',
            default => 'libricemath_graph_invariants_capi.so',
        };
    }

    /** Give the places to try, in order. */
    public static function candidates(?string $bundled = null): array
    {
        $found = [];
        $env = getenv(self::ENV);
        if (is_string($env) && $env !== '') {
            $found[] = $env;
        }
        $found[] = ($bundled ?? dirname(__DIR__) . '/lib') . '/' . self::fileName();
        $found[] = self::fileName();
        return $found;
    }

    /**
     * Load the C library with the declarations.
     *
     * @param list<string>|null $candidates the places to try (the default order when null)
     * @throws GraphInvariantsException with the kind Load, naming each place that was tried
     */
    public static function load(?array $candidates = null): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new GraphInvariantsException(ErrorKind::Load, 0, 'library', 'the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach ($candidates ?? self::candidates() as $place) {
            try {
                if (str_contains($place, '/') || str_contains($place, '\\')) {
                    if (!is_file($place)) {
                        $tried[] = $place . ' (no such file)';
                        continue;
                    }
                }
                return \FFI::cdef($declarations, $place);
            } catch (\FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        throw new GraphInvariantsException(
            ErrorKind::Load,
            0,
            'library',
            'the C library was not found; tried: ' . implode('; ', $tried)
            . '; set ' . self::ENV . ' to the full path of the C library',
        );
    }
}
