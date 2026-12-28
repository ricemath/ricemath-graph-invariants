<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** A 128-bit integer: the value is hi * 2^64 + lo, with the 64 bits of each part as a PHP int. */
final readonly class UInt128 implements \Stringable
{
    public function __construct(public int $lo, public int $hi)
    {
    }

    /** Give the decimal text of the value. */
    public function __toString(): string
    {
        return Wide::unsigned($this->hi, $this->lo);
    }
}
