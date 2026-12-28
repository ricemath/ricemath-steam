<?php

declare(strict_types=1);

// Shared by the test programs: every PHP message is an error, and `check` ends the run on a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require __DIR__ . '/autoload.php';

function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** @return list<string> the lines of a file that are not comments or empty */
function dataLines(string $relative): array
{
    $lines = file(repoRoot() . '/' . $relative, FILE_IGNORE_NEW_LINES);
    check($lines !== false, "cannot read $relative");
    return array_values(array_filter($lines, static fn (string $l): bool => $l !== '' && $l[0] !== '#'));
}

function camel(string $snake): string
{
    $parts = explode('_', $snake);
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** Read a number of the data files. */
function num(string $s): float
{
    return match ($s) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}
