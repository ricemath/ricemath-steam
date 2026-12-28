<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h

declare(strict_types=1);

namespace RiceMath\Steam;

final readonly class State
{
    public function __construct(
        public float $p,
        public float $t,
        public float $rho,
        public float $v,
        public float $u,
        public float $h,
        public float $s,
        public float $cp,
        public float $cv,
        public float $w,
    ) {
    }

    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->p,
            (float) $c->t,
            (float) $c->rho,
            (float) $c->v,
            (float) $c->u,
            (float) $c->h,
            (float) $c->s,
            (float) $c->cp,
            (float) $c->cv,
            (float) $c->w,
        );
    }
}
