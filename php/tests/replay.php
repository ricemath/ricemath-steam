<?php

declare(strict_types=1);

// Replays tests/fixtures/values.tsv and values_f32.tsv (double and float) and
// tests/data/uncertain_reference.tsv with the tolerances of the Java tests.
require __DIR__ . '/bootstrap.php';

use RiceMath\Steam\ErrorKind;
use RiceMath\Steam\Measured;
use RiceMath\Steam\Region;
use RiceMath\Steam\Steam;
use RiceMath\Steam\StateMeasured;
use RiceMath\Steam\SteamException;
use RiceMath\Steam\Uncertain;

function replay(string $file, bool $f32): array
{
    $eps = $f32 ? 2.0 ** -23 : 2.0 ** -52;
    $failures = [];
    $last = [];
    $rows = 0;
    $errors = 0;
    $seen = [];
    foreach (dataLines("tests/fixtures/$file") as $line) {
        if (str_starts_with($line, 'function' . "\t")) {
            continue;
        }
        $r = explode("\t", $line);
        $key = explode('.', $r[0], 2);
        $args = [num($r[1])];
        if ($r[2] !== '-') {
            $args[] = num($r[2]);
        }
        $method = camel($key[0]) . ($f32 ? 'F32' : '');
        check(method_exists(Steam::class, $method), "no method $method for $r[0]");
        $seen[$r[0]] = true;
        $at = "$file $r[0](" . implode(', ', array_map(static fn (float $x): string => var_export($x, true), $args)) . ')';
        $rows++;
        $got = null;
        $error = null;
        try {
            $got = Steam::$method(...$args);
        } catch (SteamException $e) {
            $error = $e;
        }
        if ($r[3] !== '-') {
            $errors++;
            $want = explode(':', $r[3], 2);
            $kind = match ($want[0]) {
                'InvalidInput' => ErrorKind::InvalidInput,
                'OutOfRange' => ErrorKind::OutOfRange,
                default => ErrorKind::NoValue,
            };
            if ($error === null || $error->kind !== $kind || (isset($want[1]) && $want[1] !== $error->field)) {
                $failures[] = "$at: expected $r[3], got " . ($error === null ? 'no error' : $error->getMessage());
            }
            continue;
        }
        if ($error !== null) {
            $failures[] = "$at: unexpected " . $error->getMessage();
            continue;
        }
        if ($got instanceof Region) {
            $y = (float) $got->value;
        } elseif (isset($key[1])) {
            $y = (float) $got->{$key[1]};
        } else {
            $y = (float) $got;
        }
        $o = num($r[4]);
        $bound = num($r[6]) * $eps * num($r[5]);
        if (!(abs($y - $o) <= $bound)) {
            $failures[] = "$at: route O: got " . var_export($y, true) . " oracle $o bound $bound";
        }
        if ($r[7] !== '-' && $r[8] !== '-' && !(abs($y - num($r[7])) <= $bound + num($r[8]))) {
            $failures[] = "$at: route T";
        }
        if ($r[9] !== '-') {
            $prev = $last[$r[10]] ?? null;
            $last[$r[10]] = [$y, $bound];
            if ($prev !== null) {
                $step = $r[9] === 'up' ? $y - $prev[0] : $prev[0] - $y;
                if (-$step > 2 * max($bound, $prev[1])) {
                    $failures[] = "$at: route P";
                }
            }
        }
    }
    check($rows > 5000 && $errors > 100, "too few rows: $rows $errors");
    check($failures === [], count($failures) . " failed rows in $file:\n" . implode("\n", array_slice($failures, 0, 20)));
    return [$rows, array_keys($seen)];
}

function near(float $a, float $b, float $scale): bool
{
    return abs($a - $b) <= 1e-9 * max(abs($a), abs($b)) + 1e-14 * (1.0 + abs($scale));
}

function uncertain(): int
{
    $rows = 0;
    foreach (dataLines('tests/data/uncertain_reference.tsv') as $line) {
        $c = explode("\t", $line);
        $xs = array_map('floatval', explode(',', $c[1]));
        $name = $c[0] === 'conductivity_background' ? 'thermal_conductivity_background' : $c[0];
        $method = camel($name) . 'Propagate';
        check(method_exists(Uncertain::class, $method), "no method $method");
        $r = Uncertain::$method($xs, array_fill(0, count($xs), 0.0), null, true);
        $index = (int) $c[2];
        $out = $r->results[$index];
        check($out->isAvailable(), "$line: unavailable");
        check(near($out->value, (float) $c[3], 0.0), "$line: value $out->value");
        $g = $r->gradient[$index];
        check(count($g) === count($c) - 4, "$line: gradient length");
        foreach ($g as $i => $x) {
            check(near($x, (float) $c[4 + $i], $out->value), "$line: gradient $x, want $c[$i]");
        }
        check($out->stdDev === 0.0, "$line: stdDev of exact inputs");
        // The Measured call must give the same value as the propagate call.
        $call = camel($name);
        $m = Uncertain::$call(...array_map(Measured::exact(...), $xs));
        $list = match (true) {
            is_array($m) => $m,
            $m instanceof StateMeasured => [$m->p, $m->t, $m->rho, $m->v, $m->u, $m->h, $m->s, $m->cp, $m->cv, $m->w],
            default => [$m],
        };
        $one = $list[$index];
        check(near($one->value, $out->value, 0.0), "$line: Measured call differs from propagate");
        $rows++;
    }
    check($rows > 250, "rows: $rows");
    return $rows;
}

[$a, $namesA] = replay('values.tsv', false);
[$b, $namesB] = replay('values_f32.tsv', true);
$u = uncertain();
$reflection = new ReflectionClass(Steam::class);
$withData = [];
foreach (array_merge($namesA, $namesB) as $n) {
    $withData[camel(explode('.', $n, 2)[0])] = true;
}
foreach ($reflection->getMethods(ReflectionMethod::IS_STATIC) as $method) {
    $n = $method->getName();
    if (!str_ends_with($n, "F32") && !isset($withData[$n])) {
        echo "no replay data for Steam::$n: the fixture files have no row for this function\n";
    }
}
echo "replay ok: $a double rows, $b float rows, $u uncertain rows\n";
