<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h

declare(strict_types=1);

namespace RiceMath\Steam;

final readonly class StateMeasured
{
    public function __construct(
        public Measured $p,
        public Measured $t,
        public Measured $rho,
        public Measured $v,
        public Measured $u,
        public Measured $h,
        public Measured $s,
        public Measured $cp,
        public Measured $cv,
        public Measured $w,
    ) {
    }

    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->p),
            Measured::fromC($c->t),
            Measured::fromC($c->rho),
            Measured::fromC($c->v),
            Measured::fromC($c->u),
            Measured::fromC($c->h),
            Measured::fromC($c->s),
            Measured::fromC($c->cp),
            Measured::fromC($c->cv),
            Measured::fromC($c->w),
        );
    }
}
