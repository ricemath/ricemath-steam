<?php

declare(strict_types=1);

// Errors: kind, field, reason, position and the standard deviation errors.
require __DIR__ . '/bootstrap.php';

use RiceMath\Steam\ErrorKind;
use RiceMath\Steam\Measured;
use RiceMath\Steam\Native;
use RiceMath\Steam\Steam;
use RiceMath\Steam\SteamException;
use RiceMath\Steam\Uncertain;

function caught(callable $call): SteamException
{
    try {
        $call();
    } catch (SteamException $e) {
        return $e;
    }
    check(false, 'no exception');
}

$e = caught(static fn () => Steam::region1(-1.0, 300.0));
check($e->kind === ErrorKind::InvalidInput, 'kind of a negative pressure');
check($e->field === 'p' && $e->reason === 'must be finite and greater than 0', 'field and reason: ' . $e->getMessage());
check($e->position === 0, 'position of p');

$e = caught(static fn () => Steam::region1(3.0, 1000.0));
check($e->kind === ErrorKind::OutOfRange && $e->field === 't' && $e->position === 1, 'out of range t');

$e = caught(static fn () => Steam::region1F32(3.0, NAN));
check($e->kind === ErrorKind::InvalidInput && $e->field === 't', 'NaN in the float form');

$e = caught(static fn () => Uncertain::region1(new Measured(3.0, -1.0), Measured::exact(300.0)));
check($e->kind === ErrorKind::InvalidStdDev && $e->field === 'p', 'negative standard deviation: ' . $e->getMessage());

try {
    Uncertain::b23PressurePropagate([300.0], [0.1, 0.2]);
    check(false, 'a wrong length must fail');
} catch (InvalidArgumentException) {
    // Expected: the lists must have one element for each input.
}

check(Native::errorKindName(1) === 'invalid_input', 'kind name: ' . Native::errorKindName(1));
check(Native::errorKind(1 + 256) === 1, 'kind of a status with a position');
check(Steam::version() !== '', 'version text');
$near = Uncertain::saturationPressure(new Measured(273.15, 0.1));
check(($near->note & 255) === 1 && $near->noteText !== '', 'near_limit note at the lower limit of t');
echo "errors ok\n";
