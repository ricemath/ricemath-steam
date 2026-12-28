<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** The one exception of the package: it holds the kind and the error detail of the C library. */
final class SteamException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly ?int $position = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $where = $field === '' ? '' : ' ' . $field;
        parent::__construct($kind->name . $where . ': ' . $reason);
    }

    /** Build the exception from a status code and an `rm_steam_error_detail`. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $set = (int) $detail->set;
        $kind = ErrorKind::tryFrom(Native::errorKind($status)) ?? ErrorKind::UnknownError;
        $position = intdiv($status, 256);
        return new self(
            $kind,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $position > 0 ? $position - 1 : null,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }
}
