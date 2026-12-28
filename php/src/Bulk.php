<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** One call for a whole column of rows. */
final class Bulk
{
    /** The id of a function, or a negative number (-4 unknown name). */
    public static function functionId(string $name): int
    {
        return Native::ffi()->rm_steam_function_id($name);
    }

    /** The number of functions that `callBatch` knows. */
    public static function functionCount(): int
    {
        return Native::ffi()->rm_steam_function_count();
    }

    /**
     * The number of inputs and results of a function.
     *
     * @return array{int, int}
     */
    public static function functionShape(int $function): array
    {
        $ffi = Native::ffi();
        $in = $ffi->new('size_t[1]');
        $out = $ffi->new('size_t[1]');
        $status = $ffi->rm_steam_function_shape($function, $in, $out);
        if ($status !== 0) {
            throw new \InvalidArgumentException("unknown function id $function");
        }
        return [(int) $in[0], (int) $out[0]];
    }

    /**
     * Call a function for many rows. A column of length 1 is used for every row.
     *
     * @param list<list<float>> $columns one column for each input
     * @return array{results: list<list<float>>, status: list<int>} a bad row has NaN and a status above 0
     */
    public static function callBatch(string $name, array $columns): array
    {
        $ffi = Native::ffi();
        $id = self::functionId($name);
        if ($id < 0) {
            throw new \InvalidArgumentException("unknown bulk function $name");
        }
        [$nIn, $nOut] = self::functionShape($id);
        if (count($columns) !== $nIn) {
            throw new \InvalidArgumentException("$name needs $nIn columns");
        }
        $rows = 1;
        foreach ($columns as $column) {
            $rows = max($rows, count($column));
        }
        $inputs = $ffi->new("double*[$nIn]");
        $lens = $ffi->new("size_t[$nIn]");
        $keep = [];
        foreach ($columns as $i => $column) {
            $c = $ffi->new('double[' . max(1, count($column)) . ']');
            foreach (array_values($column) as $j => $v) {
                $c[$j] = (float) $v;
            }
            $keep[] = $c;
            $inputs[$i] = \FFI::addr($c[0]);
            $lens[$i] = count($column);
        }
        $outputs = $ffi->new("double*[$nOut]");
        for ($k = 0; $k < $nOut; $k++) {
            $col = $ffi->new("double[$rows]");
            $keep[] = $col;
            $outputs[$k] = \FFI::addr($col[0]);
        }
        $status = $ffi->new("int32_t[$rows]");
        $code = $ffi->rm_steam_call_batch($id, $rows, $inputs, $lens, $outputs, $status);
        if ($code !== 0) {
            throw new \InvalidArgumentException("$name: batch call failed with code $code");
        }
        $results = [];
        for ($k = 0; $k < $nOut; $k++) {
            $list = [];
            for ($r = 0; $r < $rows; $r++) {
                $list[] = (float) $outputs[$k][$r];
            }
            $results[] = $list;
        }
        $rowStatus = [];
        for ($r = 0; $r < $rows; $r++) {
            $rowStatus[] = (int) $status[$r];
        }
        return ['results' => $results, 'status' => $rowStatus];
    }
}
