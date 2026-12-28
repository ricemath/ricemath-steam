<?php

declare(strict_types=1);

// Loader: order of the search, and the text of the error.
require __DIR__ . '/bootstrap.php';

use RiceMath\Steam\Loader;

$lib = getenv('RICEMATH_STEAM_LIB');
check($lib !== false && is_file($lib), 'RICEMATH_STEAM_LIB must name the built library');

// 1. The variable names a file.
check(Loader::load($lib, '/nonexistent') instanceof FFI, 'the variable');

// 2. A bad variable falls to php/lib; a folder with the library works.
$dir = sys_get_temp_dir() . '/ricemath-loader-' . getmypid();
mkdir($dir);
symlink($lib, $dir . '/' . Loader::fileName());
check(Loader::load('/nonexistent/lib.so', $dir) instanceof FFI, 'php/lib after a bad variable');
check(Loader::load(null, $dir) instanceof FFI, 'php/lib with no variable');
unlink($dir . '/' . Loader::fileName());
rmdir($dir);

// 3. Nothing works: the error names each place that was tried.
try {
    Loader::load('/nonexistent/lib.so', '/nonexistent');
    check(false, 'the loader must fail');
} catch (RuntimeException $e) {
    foreach (['RICEMATH_STEAM_LIB', '/nonexistent/lib.so', 'php/lib', 'system search', Loader::fileName()] as $word) {
        check(str_contains($e->getMessage(), $word), "the error does not name $word: " . $e->getMessage());
    }
}
echo "loader ok\n";
