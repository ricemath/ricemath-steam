<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** A number with a standard deviation. `note` is 0, or the code of a warning (see `noteText`). */
final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev = 0.0,
        public int $note = 0,
        public string $noteText = '',
    ) {
    }

    /** A number with no uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }

    /** True when the library gave no value (note kind 2). */
    public function isAvailable(): bool
    {
        return !is_nan($this->value);
    }

    /** Read an `rm_measured_out` or `rm_measured_out_f32`. */
    public static function fromC(\FFI\CData $c): self
    {
        $note = (int) $c->note;
        return new self((float) $c->value, (float) $c->std_dev, $note, Native::noteText($note));
    }

    /** Make a C `rm_measured` or `rm_measured_f32` to pass by value. */
    public function toC(string $ctype): \FFI\CData
    {
        $c = Native::ffi()->new($ctype);
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
        return $c;
    }
}
