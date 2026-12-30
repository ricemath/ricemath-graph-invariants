<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** An integer polynomial: the coefficients start at the constant term. */
final readonly class Polynomial
{
    /** @param list<Int128> $coefficients degree + 1 values */
    public function __construct(public int $degree, public array $coefficients)
    {
    }
}
