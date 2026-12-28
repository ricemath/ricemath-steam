<?php

declare(strict_types=1);

namespace RiceMath\Steam;

/** The result of a `...Propagate` call: one `Measured` for each output, and the gradient. */
final readonly class Propagation
{
    /**
     * @param list<Measured> $results one for each output
     * @param list<list<float>>|null $gradient row for each output, column for each input
     */
    public function __construct(public array $results, public ?array $gradient)
    {
    }
}
