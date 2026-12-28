<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** The error of a call. It has the kind and the fields of the error detail of the C library. */
final class GraphInvariantsException extends \RuntimeException
{
    public const DETAIL_EXPECTED = 1;
    public const DETAIL_FOUND = 2;
    public const DETAIL_INDEX = 4;
    public const DETAIL_EXPECTED_VALUE = 8;
    public const DETAIL_FOUND_VALUE = 16;

    /**
     * @param int $code the status of the C call: kind + 256 * (argument position + 1)
     * @param int $set the bits of the numeric fields that are present
     */
    public function __construct(
        public readonly ErrorKind $kind,
        int $code,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->value . ': ' . $reason . ' (field ' . $field . ', code ' . $code . ')', $code);
    }

    /** Make the error from a status and the error detail that the C library filled. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        return new self(
            ErrorKind::fromKind($status & 0xFF),
            $status,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }
}
