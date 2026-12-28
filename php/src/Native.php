<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** Helpers of the wrapper. Not part of the interface of the package. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** Give the loaded C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= Loader::load();
    }

    /** Make an error detail for one call. */
    public static function detail(): \FFI\CData
    {
        return self::ffi()->new('rm_graphinv_error_detail');
    }

    /** Throw the error of a status that is not zero. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status !== 0) {
            throw GraphInvariantsException::fromDetail($status, $detail);
        }
    }

    /** Check a size argument. */
    public static function size(int $value, string $name): int
    {
        if ($value < 0) {
            throw new \InvalidArgumentException($name . ' must not be negative');
        }
        return $value;
    }

    /** Check an argument of 32 bits. */
    public static function u32(int $value, string $name): int
    {
        if ($value < 0 || $value > 0xFFFFFFFF) {
            throw new \InvalidArgumentException($name . ' must be from 0 to 4294967295');
        }
        return $value;
    }

    /** Make a buffer of at least one element. */
    public static function buffer(string $type, int $length): \FFI\CData
    {
        return self::ffi()->new($type . '[' . max(1, self::size($length, 'length')) . ']');
    }

    /** Copy the first count elements of a buffer to a list. */
    public static function list(\FFI\CData $buffer, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; ++$i) {
            $out[] = $buffer[$i];
        }
        return $out;
    }

    /** Make the C graph of a Graph. */
    public static function graph(Graph $graph): \FFI\CData
    {
        $c = self::ffi()->new('rm_graphinv_graph');
        $c->n = self::u32($graph->n, 'n');
        for ($i = 0; $i < 32; ++$i) {
            $c->adjacency[$i] = self::u32($graph->adjacency[$i] ?? 0, 'adjacency');
        }
        return $c;
    }

    /** Make a Graph of a C graph. */
    public static function readGraph(\FFI\CData $c): Graph
    {
        $adjacency = [];
        for ($i = 0; $i < 32; ++$i) {
            $adjacency[] = (int) $c->adjacency[$i];
        }
        return new Graph((int) $c->n, $adjacency);
    }

    /** Make a Polynomial of a C polynomial. */
    public static function readPoly(\FFI\CData $c): Polynomial
    {
        $coefficients = [];
        for ($i = 0; $i <= $c->degree; ++$i) {
            $coefficients[] = new Int128((int) $c->coefficients[$i]->lo, (int) $c->coefficients[$i]->hi);
        }
        return new Polynomial((int) $c->degree, $coefficients);
    }

    /** Make a Tutte of a C Tutte polynomial. */
    public static function readTutte(\FFI\CData $c): Tutte
    {
        $coefficients = [];
        for ($i = 0; $i < 625; ++$i) {
            $coefficients[] = (int) $c->coefficients[$i];
        }
        return new Tutte((int) $c->x_degree, (int) $c->y_degree, $coefficients);
    }

    /** Make a UInt128 of a C value. */
    public static function readU128(\FFI\CData $c): UInt128
    {
        return new UInt128((int) $c->lo, (int) $c->hi);
    }

    /** Give a C text as a PHP string. */
    public static function text(mixed $value): string
    {
        return is_string($value) ? $value : \FFI::string($value);
    }
}
