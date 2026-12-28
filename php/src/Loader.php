<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** Finds the C library: `RICEMATH_STEAM_LIB`, then `php/lib/`, then the system search. */
final class Loader
{
    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_steam_capi.dylib',
            'Windows' => 'ricemath_steam_capi.dll',
            default => 'libricemath_steam_capi.so',
        };
    }

    /** Open the library. `$env` is the value of `RICEMATH_STEAM_LIB` or null; `$libDir` is `php/lib`. */
    public static function load(?string $env, string $libDir): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        $candidates = [];
        if ($env !== null && $env !== '') {
            $candidates[] = ['RICEMATH_STEAM_LIB', $env];
        }
        $candidates[] = ['php/lib', rtrim($libDir, '/') . '/' . self::fileName()];
        $candidates[] = ['system search', self::fileName()];
        foreach ($candidates as [$label, $path]) {
            if ($label !== 'system search' && !is_file($path)) {
                $tried[] = "$label: $path (no such file)";
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = "$label: $path (" . $e->getMessage() . ')';
            }
        }
        $text = 'cannot load the ricemath steam C library; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_STEAM_LIB to the file ' . self::fileName()
            . ', and check that ffi.enable is 1.';
        throw new \RuntimeException($text);
    }
}
