<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h

declare(strict_types=1);

namespace RiceMath\Steam;

final readonly class WholeState
{
    public function __construct(
        public int $phase,
        public Region $region,
        public State $state,
        public ?float $saturationTemperature,
        public ?float $saturationPressure,
        public ?float $differenceToSaturation,
        public float $viscosity,
        public ?float $thermalConductivity,
    ) {
    }

    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (int) $c->phase,
            Region::from($c->region),
            State::fromC($c->state),
            $c->has_saturation_temperature !== 0 ? (float) $c->saturation_temperature : null,
            $c->has_saturation_pressure !== 0 ? (float) $c->saturation_pressure : null,
            $c->has_difference_to_saturation !== 0 ? (float) $c->difference_to_saturation : null,
            (float) $c->viscosity,
            $c->has_thermal_conductivity !== 0 ? (float) $c->thermal_conductivity : null,
        );
    }
}
