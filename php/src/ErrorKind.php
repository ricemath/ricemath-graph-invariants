<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** The kind of an error. The first five values are the kinds of the C library. */
enum ErrorKind: string
{
    case InvalidInput = 'invalid_input';
    case NoValue = 'no_value';
    case NullPointer = 'null_pointer';
    case Panic = 'panic';
    case UnknownError = 'unknown_error';
    /** The C library could not be loaded. */
    case Load = 'load';

    /** Give the kind for the number of the C library (the low byte of a status). */
    public static function fromKind(int $kind): self
    {
        return match ($kind) {
            1 => self::InvalidInput,
            2 => self::NoValue,
            3 => self::NullPointer,
            4 => self::Panic,
            default => self::UnknownError,
        };
    }
}
