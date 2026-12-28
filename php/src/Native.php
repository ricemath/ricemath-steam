<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** Shared helpers of the generated classes: the loaded library, the status check and propagation. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The loaded C library (loaded one time). */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            $env = getenv('RICEMATH_STEAM_LIB');
            self::$ffi = Loader::load($env === false ? null : $env, dirname(__DIR__) . '/lib');
        }
        return self::$ffi;
    }

    /** Throw a `SteamException` when the status is not 0. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status !== 0) {
            throw SteamException::fromDetail($status, $detail);
        }
    }

    /**
     * Read a C array of numbers.
     *
     * @return list<float>
     */
    public static function floats(\FFI\CData $array, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = (float) $array[$i];
        }
        return $list;
    }

    /**
     * Read a C array of `rm_measured_out` values.
     *
     * @return list<Measured>
     */
    public static function measureds(\FFI\CData $array, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = Measured::fromC($array[$i]);
        }
        return $list;
    }

    /** The kind number of a status code. */
    public static function errorKind(int $status): int
    {
        return self::ffi()->rm_steam_error_kind($status);
    }

    /** The static name of the kind of a status code. */
    public static function errorKindName(int $status): string
    {
        return \FFI::string(self::ffi()->rm_steam_error_kind_name($status));
    }

    /** The version of the C library. */
    public static function version(): string
    {
        return \FFI::string(self::ffi()->rm_steam_version());
    }

    /** The text of a note code; an empty text for 0. */
    public static function noteText(int $note): string
    {
        if ($note === 0) {
            return '';
        }
        return \FFI::string(self::ffi()->rm_steam_note_text($note));
    }

    /**
     * Call a `_propagate` function of the C library.
     *
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function propagate(
        string $function,
        int $inputs,
        int $results,
        array $value,
        array $stdDev,
        ?array $corr,
        bool $gradient,
    ): Propagation {
        if (count($value) !== $inputs || count($stdDev) !== $inputs) {
            throw new \InvalidArgumentException("$function needs $inputs values and standard deviations");
        }
        $ffi = self::ffi();
        $cValue = $ffi->new("double[$inputs]");
        $cStd = $ffi->new("double[$inputs]");
        for ($i = 0; $i < $inputs; $i++) {
            $cValue[$i] = (float) $value[$i];
            $cStd[$i] = (float) $stdDev[$i];
        }
        $cCorr = null;
        if ($corr !== null) {
            $cCorr = $ffi->new('double[' . ($inputs * $inputs) . ']');
            for ($i = 0; $i < $inputs; $i++) {
                for ($j = 0; $j < $inputs; $j++) {
                    $cCorr[$i * $inputs + $j] = (float) $corr[$i][$j];
                }
            }
        }
        $outValue = $ffi->new("double[$results]");
        $outStd = $ffi->new("double[$results]");
        $outNote = $ffi->new("int32_t[$results]");
        $outGrad = $gradient ? $ffi->new('double[' . ($results * $inputs) . ']') : null;
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->$function($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad,
            \FFI::addr($detail));
        self::check($status, $detail);
        $list = [];
        $grad = null;
        for ($k = 0; $k < $results; $k++) {
            $note = (int) $outNote[$k];
            $list[] = new Measured((float) $outValue[$k], (float) $outStd[$k], $note, self::noteText($note));
            if ($outGrad !== null) {
                $row = [];
                for ($i = 0; $i < $inputs; $i++) {
                    $row[] = (float) $outGrad[$k * $inputs + $i];
                }
                $grad[] = $row;
            }
        }
        return new Propagation($list, $grad);
    }
}
