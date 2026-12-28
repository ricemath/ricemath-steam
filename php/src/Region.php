<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** The IF97 region code that `Steam::regionOf` returns. */
enum Region: int
{
    case Liquid = 1;
    case Steam = 2;
    case DenseFluid = 3;
    case HighTemperatureSteam = 5;
}
