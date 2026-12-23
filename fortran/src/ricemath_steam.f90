!> Fortran binding of the ricemath steam C library (capi/include/ricemath_steam.h).
!> Every function returns a status: 0 is success, else kind + 256 * (position + 1).
!> Units: pressure MPa, temperature K, density kg/m^3, specific volume m^3/kg,
!> energies kJ/kg, entropy and heat capacities kJ/(kg K), speed of sound m/s,
!> viscosity Pa s, thermal conductivity W/(m K), surface tension N/m.
module ricemath_steam
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t, c_int64_t, c_char, &
       c_ptr, c_null_char, c_associated, c_f_pointer
  implicit none
  private
  public :: rm_steam_error_detail, rm_steam_state, rm_steam_state_f32
  public :: steam_kind, steam_kind_name, steam_version, steam_field_name
  public :: RM_STEAM_OK, RM_STEAM_INVALID_INPUT, RM_STEAM_OUT_OF_RANGE, RM_STEAM_NO_VALUE
  public :: RM_STEAM_NULL_POINTER, RM_STEAM_PANIC, RM_STEAM_UNKNOWN_ERROR
  public :: RM_STEAM_REGION_1, RM_STEAM_REGION_2, RM_STEAM_REGION_3, RM_STEAM_REGION_5
  integer(c_int32_t), parameter :: RM_STEAM_OK = 0, RM_STEAM_INVALID_INPUT = 1, &
       RM_STEAM_OUT_OF_RANGE = 2, RM_STEAM_NO_VALUE = 3, RM_STEAM_NULL_POINTER = 4, &
       RM_STEAM_PANIC = 5, RM_STEAM_UNKNOWN_ERROR = 6
  integer(c_int32_t), parameter :: RM_STEAM_REGION_1 = 1, RM_STEAM_REGION_2 = 2, &
       RM_STEAM_REGION_3 = 3, RM_STEAM_REGION_5 = 5

  type, bind(c) :: rm_steam_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_steam_error_detail

  type, bind(c) :: rm_steam_state
    real(c_double) :: p, t, rho, v, u, h, s, cp, cv, w
  end type rm_steam_state

  type, bind(c) :: rm_steam_state_f32
    real(c_float) :: p, t, rho, v, u, h, s, cp, cv, w
  end type rm_steam_state_f32
  public :: rm_steam_region1, &
       rm_steam_region1_f32, &
       rm_steam_region2, &
       rm_steam_region2_f32, &
       rm_steam_region3, &
       rm_steam_region3_f32, &
       rm_steam_region5, &
       rm_steam_region5_f32, &
       rm_steam_state_pt, &
       rm_steam_state_pt_f32, &
       rm_steam_saturated_liquid, &
       rm_steam_saturated_liquid_f32, &
       rm_steam_saturated_vapor, &
       rm_steam_saturated_vapor_f32, &
       rm_steam_saturation_pressure, &
       rm_steam_saturation_pressure_f32, &
       rm_steam_saturation_temperature, &
       rm_steam_saturation_temperature_f32, &
       rm_steam_b23_pressure, &
       rm_steam_b23_pressure_f32, &
       rm_steam_b23_temperature, &
       rm_steam_b23_temperature_f32, &
       rm_steam_surface_tension, &
       rm_steam_surface_tension_f32, &
       rm_steam_viscosity, &
       rm_steam_viscosity_f32, &
       rm_steam_thermal_conductivity_background, &
       rm_steam_thermal_conductivity_background_f32, &
       rm_steam_region_of, &
       rm_steam_region_of_f32, &
       rm_steam_saturation_pressure_slope, &
       rm_steam_saturation_pressure_slope_f32, &
       rm_steam_saturation_temperature_slope, &
       rm_steam_saturation_temperature_slope_f32, &
       rm_steam_vaporization_enthalpy, &
       rm_steam_vaporization_enthalpy_f32, &
       rm_steam_region3_pt, &
       rm_steam_region3_pt_f32, &
       rm_steam_saturated_liquid_region3, &
       rm_steam_saturated_liquid_region3_f32, &
       rm_steam_saturated_vapor_region3, &
       rm_steam_saturated_vapor_region3_f32, &
       rm_steam_region5_thermal_coefficients, &
       rm_steam_region5_thermal_coefficients_f32, &
       rm_steam_region5_ph, &
       rm_steam_region5_ph_f32, &
       rm_steam_region5_ps, &
       rm_steam_region5_ps_f32, &
       rm_steam_state_ph, &
       rm_steam_state_ph_f32, &
       rm_steam_state_ps, &
       rm_steam_state_ps_f32, &
       rm_steam_thermal_coefficients_pt, &
       rm_steam_thermal_coefficients_pt_f32, &
       rm_steam_quality_ph, &
       rm_steam_quality_ph_f32, &
       rm_steam_quality_ps, &
       rm_steam_quality_ps_f32, &
       rm_steam_wet_properties_px, &
       rm_steam_wet_properties_px_f32, &
       rm_steam_thermal_conductivity_rho_t, &
       rm_steam_thermal_conductivity_rho_t_f32, &
       rm_steam_region2_metastable, &
       rm_steam_region2_metastable_f32, &
       rm_steam_dielectric_constant, &
       rm_steam_dielectric_constant_f32, &
       rm_steam_refractive_index, &
       rm_steam_refractive_index_f32
  interface
    function rm_steam_region1(p, t, out, detail) &
         bind(c, name="rm_steam_region1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region1
    function rm_steam_region1_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region1_f32
    function rm_steam_region2(p, t, out, detail) &
         bind(c, name="rm_steam_region2") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2
    function rm_steam_region2_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region2_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_f32
    function rm_steam_region3(rho, t, out, detail) &
         bind(c, name="rm_steam_region3") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3
    function rm_steam_region3_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_region3_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_f32
    function rm_steam_region5(p, t, out, detail) &
         bind(c, name="rm_steam_region5") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5
    function rm_steam_region5_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region5_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_f32
    function rm_steam_state_pt(p, t, out, detail) &
         bind(c, name="rm_steam_state_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_pt
    function rm_steam_state_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_state_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_pt_f32
    function rm_steam_saturated_liquid(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid
    function rm_steam_saturated_liquid_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_f32
    function rm_steam_saturated_vapor(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor
    function rm_steam_saturated_vapor_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_f32
    function rm_steam_saturation_pressure(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure
    function rm_steam_saturation_pressure_f32(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_f32
    function rm_steam_saturation_temperature(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature
    function rm_steam_saturation_temperature_f32(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_f32
    function rm_steam_b23_pressure(t, out, detail) &
         bind(c, name="rm_steam_b23_pressure") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_pressure
    function rm_steam_b23_pressure_f32(t, out, detail) &
         bind(c, name="rm_steam_b23_pressure_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_pressure_f32
    function rm_steam_b23_temperature(p, out, detail) &
         bind(c, name="rm_steam_b23_temperature") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_temperature
    function rm_steam_b23_temperature_f32(p, out, detail) &
         bind(c, name="rm_steam_b23_temperature_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_temperature_f32
    function rm_steam_surface_tension(t, out, detail) &
         bind(c, name="rm_steam_surface_tension") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_surface_tension
    function rm_steam_surface_tension_f32(t, out, detail) &
         bind(c, name="rm_steam_surface_tension_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_surface_tension_f32
    function rm_steam_viscosity(rho, t, out, detail) &
         bind(c, name="rm_steam_viscosity") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_viscosity
    function rm_steam_viscosity_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_viscosity_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_viscosity_f32
    function rm_steam_thermal_conductivity_background(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_background") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_background
    function rm_steam_thermal_conductivity_background_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_background_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_background_f32
    function rm_steam_region_of(p, t, out, detail) &
         bind(c, name="rm_steam_region_of") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      integer(c_int32_t), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region_of
    function rm_steam_region_of_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region_of_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      integer(c_int32_t), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region_of_f32
    function rm_steam_saturation_pressure_slope(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_slope") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_slope
    function rm_steam_saturation_pressure_slope_f32(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_slope_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_slope_f32
    function rm_steam_saturation_temperature_slope(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_slope") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_slope
    function rm_steam_saturation_temperature_slope_f32(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_slope_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_slope_f32
    function rm_steam_vaporization_enthalpy(t, out, detail) &
         bind(c, name="rm_steam_vaporization_enthalpy") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_vaporization_enthalpy
    function rm_steam_vaporization_enthalpy_f32(t, out, detail) &
         bind(c, name="rm_steam_vaporization_enthalpy_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_vaporization_enthalpy_f32
    function rm_steam_region3_pt(p, t, out, detail) &
         bind(c, name="rm_steam_region3_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_pt
    function rm_steam_region3_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region3_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_pt_f32
    function rm_steam_saturated_liquid_region3(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_region3") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_region3
    function rm_steam_saturated_liquid_region3_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_region3_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_region3_f32
    function rm_steam_saturated_vapor_region3(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_region3") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_region3
    function rm_steam_saturated_vapor_region3_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_region3_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_region3_f32
    function rm_steam_region5_thermal_coefficients(p, t, out, detail) &
         bind(c, name="rm_steam_region5_thermal_coefficients") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_thermal_coefficients
    function rm_steam_region5_thermal_coefficients_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region5_thermal_coefficients_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      real(c_float), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_thermal_coefficients_f32
    function rm_steam_region5_ph(p, h, out, detail) &
         bind(c, name="rm_steam_region5_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ph
    function rm_steam_region5_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_region5_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ph_f32
    function rm_steam_region5_ps(p, s, out, detail) &
         bind(c, name="rm_steam_region5_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ps
    function rm_steam_region5_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_region5_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ps_f32
    function rm_steam_state_ph(p, h, out, detail) &
         bind(c, name="rm_steam_state_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ph
    function rm_steam_state_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_state_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ph_f32
    function rm_steam_state_ps(p, s, out, detail) &
         bind(c, name="rm_steam_state_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ps
    function rm_steam_state_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_state_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ps_f32
    function rm_steam_thermal_coefficients_pt(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_coefficients_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_coefficients_pt
    function rm_steam_thermal_coefficients_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_coefficients_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      real(c_float), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_coefficients_pt_f32
    function rm_steam_quality_ph(p, h, out, detail) &
         bind(c, name="rm_steam_quality_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ph
    function rm_steam_quality_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_quality_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ph_f32
    function rm_steam_quality_ps(p, s, out, detail) &
         bind(c, name="rm_steam_quality_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ps
    function rm_steam_quality_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_quality_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ps_f32
    function rm_steam_wet_properties_px(p, x, out, detail) &
         bind(c, name="rm_steam_wet_properties_px") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: x
      real(c_double), intent(out) :: out(4)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_wet_properties_px
    function rm_steam_wet_properties_px_f32(p, x, out, detail) &
         bind(c, name="rm_steam_wet_properties_px_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: x
      real(c_float), intent(out) :: out(4)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_wet_properties_px_f32
    function rm_steam_thermal_conductivity_rho_t(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_rho_t") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_rho_t
    function rm_steam_thermal_conductivity_rho_t_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_rho_t_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_rho_t_f32
    function rm_steam_region2_metastable(p, t, out, detail) &
         bind(c, name="rm_steam_region2_metastable") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_metastable
    function rm_steam_region2_metastable_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region2_metastable_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_metastable_f32
    function rm_steam_dielectric_constant(t, rho, out, detail) &
         bind(c, name="rm_steam_dielectric_constant") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: rho
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_dielectric_constant
    function rm_steam_dielectric_constant_f32(t, rho, out, detail) &
         bind(c, name="rm_steam_dielectric_constant_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), value :: rho
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_dielectric_constant_f32
    function rm_steam_refractive_index(t, rho, wavelength, out, detail) &
         bind(c, name="rm_steam_refractive_index") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: rho
      real(c_double), value :: wavelength
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_refractive_index
    function rm_steam_refractive_index_f32(t, rho, wavelength, out, detail) &
         bind(c, name="rm_steam_refractive_index_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), value :: rho
      real(c_float), value :: wavelength
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_refractive_index_f32
    function c_error_kind(code) bind(c, name="rm_steam_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name="rm_steam_error_kind_name") result(text)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() bind(c, name="rm_steam_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version
  end interface

contains

  !> The error kind (1 to 6) of a status; 0 for success.
  function steam_kind(status) result(kind)
    integer(c_int32_t), intent(in) :: status
    integer(c_int32_t) :: kind
    kind = c_error_kind(status)
  end function steam_kind

  !> The name of the error kind of a status, for example "invalid_input".
  function steam_kind_name(status) result(name)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: name
    name = text_of(c_error_kind_name(status))
  end function steam_kind_name

  !> The version text of the C library.
  function steam_version() result(name)
    character(len=:), allocatable :: name
    name = text_of(c_version())
  end function steam_version

  !> The name of the argument that an error detail points at; "-" when none.
  function steam_field_name(detail) result(name)
    type(rm_steam_error_detail), intent(in) :: detail
    character(len=:), allocatable :: name
    integer :: i
    name = ""
    do i = 1, size(detail%field)
      if (detail%field(i) == c_null_char) exit
      name = name // detail%field(i)
    end do
    if (len(name) == 0) name = "-"
  end function steam_field_name

  function text_of(ptr) result(name)
    type(c_ptr), intent(in) :: ptr
    character(len=:), allocatable :: name
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    name = ""
    if (.not. c_associated(ptr)) return
    call c_f_pointer(ptr, chars, [256])
    n = 0
    do while (n < 256)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    name = repeat(" ", n)
    do n = 1, len(name)
      name(n:n) = chars(n)
    end do
  end function text_of

end module ricemath_steam
