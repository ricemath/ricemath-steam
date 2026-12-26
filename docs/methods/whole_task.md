# Methods of src/whole_task.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## steam_state

Definition: the record is the join of the public functions named below; it adds no equation. All properties of water or steam from pressure p (MPa, absolute) and temperature t (K), in one record. No formula is written a second time. The region comes from `region_of`. Regions 1, 2 and 5 use `state_pt`; region 3 at 647.096 K and above uses `region3_pt`. Region 3 below 647.096 K has no (p, t) function and gives `OutOfRange` with a reason that names `region3`.

The phase follows the critical point 22.064 MPa and 647.096 K: p and t above both values is `Supercritical`; t at or above the critical temperature otherwise is `Vapor`; p above the critical pressure otherwise is `Liquid`; below both, `Liquid` when p is at or above the saturation pressure at t, else `Vapor`. On the saturation line the liquid side wins.

The saturation temperature at p is `None` above the critical pressure. The saturation pressure at t is `None` at or above the critical temperature. The difference to saturation is t minus the saturation temperature. The viscosity is `viscosity(rho, t)` of the state. The thermal conductivity is `thermal_conductivity(p, t)` and is `None` when that call has no value. The viscosity limit t <= 1173.15 K applies to the whole call.

The measured form `steam_state_u` gives the same record for inputs with a standard deviation. State fields: `state_pt_u` (region 3: `region3_pt_u`). Saturation values: `saturation_temperature_u` and `saturation_pressure_u`. The difference to saturation adds the variances of t and of the saturation temperature (p and t are independent inputs here). The viscosity uses the gradient of the density with respect to p and t from `state_pt_propagate` (region 3: `region3_pt_propagate`) and the gradient of `viscosity_propagate`, joined by the chain rule; first order propagation, the standard deviation is `sqrt(sum (g_i u_i)^2)`. Phase and region come from the nominal point. A field with no derivative is `Unavailable` with the reason.
