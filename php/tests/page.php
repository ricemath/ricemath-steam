<?php

declare(strict_types=1);

// The page php/README.md: its marker is gone, each function has a line, and the example runs.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
foreach (['## Install', '## Quick start', '## Errors', '## Functions', '## Release notes'] as $head) {
    check(str_contains($page, "\n$head\n"), "the page has no $head");
}
check(!preg_match('~composer require ricemath/~', $page), 'the page must not give a composer require command');

// One table line for each function of the headers (the method name, or the C name of an excused one).
$source = '';
foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $header) {
    $source .= preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($header));
}
preg_match_all('~\b(rm_steam_\w+)\s*\(~', $source, $m);
$table = (string) substr($page, (int) strpos($page, '<!-- functions:begin -->'));
$excused = array_map(static fn (string $l): string => explode("\t", $l)[0], dataLines('php/not-in-this-package.tsv'));
$lacking = [];
foreach (array_unique($m[1]) as $name) {
    $stem = substr($name, strlen('rm_steam_'));
    $plain = preg_replace('~_f32(_u)?$|_u$~', '', $stem);
    $plain = (string) preg_replace('~_propagate(_f32)?$~', '_propagate', (string) $plain);
    $method = camel((string) $plain);
    $found = str_contains($table, '`' . $name . '`') || str_contains($table, '::' . $method . '`')
        || str_contains($table, '::' . camel($stem) . '`');
    if (!$found || (in_array($name, $excused, true) && !str_contains($table, '`' . $name . '`'))) {
        $lacking[] = $name;
    }
}
check($lacking === [], 'no line on the page for: ' . implode(', ', $lacking));

// The example and its output.
check(preg_match('~```php\n(.*?)```\n\s*It prints:\s*```text\n(.*?)```~s', $page, $found) === 1, 'no example');
$code = str_replace(
    "require 'vendor/autoload.php';",
    "require '" . __DIR__ . "/autoload.php';",
    $found[1],
);
$file = sys_get_temp_dir() . '/ricemath-page-' . getmypid() . '.php';
file_put_contents($file, $code);
$run = proc_open(
    [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
    $pipes,
);
$out = (string) stream_get_contents($pipes[1]);
$err = (string) stream_get_contents($pipes[2]);
$status = proc_close($run);
unlink($file);
check($status === 0 && $err === '', "the example failed: $err");
check($out === $found[2], "the output of the example differs:\n$out\nPage:\n$found[2]");
echo "page ok\n";
