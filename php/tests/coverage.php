<?php

declare(strict_types=1);

// Each function of the C headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

$names = [];
foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $header) {
    $text = (string) preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($header));
    preg_match_all('~\b(rm_steam_\w+)\s*\(~', $text, $m);
    $names = array_merge($names, $m[1]);
}
$names = array_values(array_unique($names));
check($names !== [], 'no function found in the C headers');

$source = '';
foreach (glob(repoRoot() . '/php/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$excused = [];
foreach (dataLines('php/not-in-this-package.tsv') as $line) {
    [$name, $reason] = explode("\t", $line, 2);
    check(trim($reason) !== '', "no reason for $name");
    $excused[$name] = $reason;
}
$missing = [];
foreach ($names as $name) {
    $called = preg_match('~\b' . preg_quote($name, '~') . '\b~', $source) === 1;
    if (!$called && !isset($excused[$name])) {
        $missing[] = $name;
    }
    check(!($called && isset($excused[$name])), "$name has a call and a line in not-in-this-package.tsv");
}
check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));
foreach (array_keys($excused) as $name) {
    check(in_array($name, $names, true), "$name in not-in-this-package.tsv is not in the headers");
}
echo 'coverage ok: ', count($names) - count($excused), " functions called, ", count($excused), " with a reason\n";
