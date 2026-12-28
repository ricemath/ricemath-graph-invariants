<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** Decimal text of 128-bit integers, with no extension. */
final class Wide
{
    /** Give the decimal text of the unsigned value hi * 2^64 + lo. */
    public static function unsigned(int $hi, int $lo): string
    {
        $limbs = [($hi >> 32) & 0xFFFFFFFF, $hi & 0xFFFFFFFF, ($lo >> 32) & 0xFFFFFFFF, $lo & 0xFFFFFFFF];
        $digits = '';
        while ($limbs !== [0, 0, 0, 0]) {
            $rest = 0;
            foreach ($limbs as $i => $limb) {
                $current = ($rest << 32) | $limb;
                $limbs[$i] = intdiv($current, 1000000000);
                $rest = $current % 1000000000;
            }
            $digits = sprintf($limbs === [0, 0, 0, 0] ? '%d' : '%09d', $rest) . $digits;
        }
        return $digits === '' ? '0' : $digits;
    }

    /** Give the decimal text of the signed value hi * 2^64 + lo (two's complement). */
    public static function signed(int $hi, int $lo): string
    {
        if ($hi >= 0) {
            return self::unsigned($hi, $lo);
        }
        $nlo = ~$lo + 1;
        $nhi = ~$hi + ($lo === 0 ? 1 : 0);
        return '-' . self::unsigned($nhi, $nlo);
    }
}
