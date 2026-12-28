<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case OutOfRange = 2;
    case NoValue = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case InvalidStdDev = 7;
    case UncertainUnsupported = 8;
}
