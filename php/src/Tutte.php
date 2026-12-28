<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** A Tutte polynomial: the coefficient of x^i y^j is coefficients[i * 25 + j]. */
final readonly class Tutte
{
    /** @param list<int> $coefficients 625 values, each the 64 bits of an unsigned number */
    public function __construct(public int $xDegree, public int $yDegree, public array $coefficients)
    {
    }

    /** Give the coefficient of x^i y^j. */
    public function coefficient(int $i, int $j): int
    {
        return $this->coefficients[$i * 25 + $j] ?? 0;
    }
}
