!> Fortran binding of the ricemath steam C library (capi/include/ricemath_steam.h).
!> Every function returns a status: 0 is success, else kind + 256 * (position + 1).
!> Units: pressure MPa, temperature K, density kg/m^3, specific volume m^3/kg,
!> energies kJ/kg, entropy and heat capacities kJ/(kg K), speed of sound m/s,
!> viscosity Pa s, thermal conductivity W/(m K), surface tension N/m.
module ricemath_steam
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t, c_int64_t, c_char, &
       c_ptr, c_null_char, c_associated, c_f_pointer, c_null_ptr, c_loc, c_size_t
  implicit none
  private
  public :: rm_steam_error_detail, rm_steam_state, rm_steam_state_f32
  public :: steam_bulk, steam_bulk_calls, steam_summary, steam_statistics, steam_stats_merge
  public :: rm_steam_state_px, rm_steam_state_tx, rm_steam_state_tv, rm_steam_state_trho, &
       rm_steam_state_pv, rm_steam_state_hs, rm_steam_state_ts, rm_steam_pressures_ts, &
       rm_steam_ionization_pkw, rm_steam_ionization_pkw_pt, rm_steam_ionization_pkw_saturated_liquid, &
       rm_steam_neutral_ph, rm_steam_property, rm_steam_property_text, rm_steam_function_count, &
       rm_steam_summary_merge
  public :: steam_kind, steam_kind_name, steam_version, steam_field_name, steam_reason
  public :: RM_STEAM_OK, RM_STEAM_INVALID_INPUT, RM_STEAM_OUT_OF_RANGE, RM_STEAM_NO_VALUE
  public :: measured, measured_out, steam_note_text, RM_STEAM_INVALID_STD_DEV
  public :: RM_STEAM_NOTE_NEAR_LIMIT, RM_STEAM_NOTE_UNAVAILABLE
  public :: RM_STEAM_NULL_POINTER, RM_STEAM_PANIC, RM_STEAM_UNKNOWN_ERROR
  public :: RM_STEAM_REGION_1, RM_STEAM_REGION_2, RM_STEAM_REGION_3, RM_STEAM_REGION_5
  integer(c_int32_t), parameter :: RM_STEAM_OK = 0, RM_STEAM_INVALID_INPUT = 1, &
       RM_STEAM_OUT_OF_RANGE = 2, RM_STEAM_NO_VALUE = 3, RM_STEAM_NULL_POINTER = 4, &
       RM_STEAM_PANIC = 5, RM_STEAM_UNKNOWN_ERROR = 6
  integer(c_int32_t), parameter :: RM_STEAM_INVALID_STD_DEV = 7
  integer(c_int32_t), parameter :: RM_STEAM_NOTE_NEAR_LIMIT = 1, RM_STEAM_NOTE_UNAVAILABLE = 2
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

  !> One input with an uncertainty: a value and its standard deviation (same unit; 0 is exact).
  type :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type measured

  !> One output: value, std_dev, gradient by input, and a note (0, near_limit or unavailable).
  !> note = kind + 256 * (input position + 1); input names the input of a near_limit note.
  type :: measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    real(c_double) :: gradient(3) = 0
    integer(c_int32_t) :: note = 0
    character(len=8) :: input = " "
  end type measured_out

  type, bind(c) :: rm_steam_state
    real(c_double) :: p, t, rho, v, u, h, s, cp, cv, w
  end type rm_steam_state

  type, bind(c) :: rm_steam_state_f32
    real(c_float) :: p, t, rho, v, u, h, s, cp, cv, w
  end type rm_steam_state_f32
  public :: rm_steam_thermal_conductivity, rm_steam_thermal_conductivity_f32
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
  interface rm_steam_region1
    function rm_steam_region1(p, t, out, detail) &
         bind(c, name="rm_steam_region1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region1
    module procedure rm_steam_region1_u
  end interface
  interface
    function rm_steam_region1_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region1_f32
  end interface
  interface rm_steam_region2
    function rm_steam_region2(p, t, out, detail) &
         bind(c, name="rm_steam_region2") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2
    module procedure rm_steam_region2_u
  end interface
  interface
    function rm_steam_region2_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region2_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_f32
  end interface
  interface rm_steam_region3
    function rm_steam_region3(rho, t, out, detail) &
         bind(c, name="rm_steam_region3") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3
    module procedure rm_steam_region3_u
  end interface
  interface
    function rm_steam_region3_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_region3_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_f32
  end interface
  interface rm_steam_region5
    function rm_steam_region5(p, t, out, detail) &
         bind(c, name="rm_steam_region5") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5
    module procedure rm_steam_region5_u
  end interface
  interface
    function rm_steam_region5_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region5_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_f32
  end interface
  interface rm_steam_state_pt
    function rm_steam_state_pt(p, t, out, detail) &
         bind(c, name="rm_steam_state_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_pt
    module procedure rm_steam_state_pt_u
  end interface
  interface
    function rm_steam_state_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_state_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_pt_f32
  end interface
  interface rm_steam_saturated_liquid
    function rm_steam_saturated_liquid(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid
    module procedure rm_steam_saturated_liquid_u
  end interface
  interface
    function rm_steam_saturated_liquid_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_f32
  end interface
  interface rm_steam_saturated_vapor
    function rm_steam_saturated_vapor(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor
    module procedure rm_steam_saturated_vapor_u
  end interface
  interface
    function rm_steam_saturated_vapor_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_f32
  end interface
  interface rm_steam_saturation_pressure
    function rm_steam_saturation_pressure(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure
    module procedure rm_steam_saturation_pressure_u
  end interface
  interface
    function rm_steam_saturation_pressure_f32(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_f32
  end interface
  interface rm_steam_saturation_temperature
    function rm_steam_saturation_temperature(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature
    module procedure rm_steam_saturation_temperature_u
  end interface
  interface
    function rm_steam_saturation_temperature_f32(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_f32
  end interface
  interface rm_steam_b23_pressure
    function rm_steam_b23_pressure(t, out, detail) &
         bind(c, name="rm_steam_b23_pressure") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_pressure
    module procedure rm_steam_b23_pressure_u
  end interface
  interface
    function rm_steam_b23_pressure_f32(t, out, detail) &
         bind(c, name="rm_steam_b23_pressure_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_pressure_f32
  end interface
  interface rm_steam_b23_temperature
    function rm_steam_b23_temperature(p, out, detail) &
         bind(c, name="rm_steam_b23_temperature") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_temperature
    module procedure rm_steam_b23_temperature_u
  end interface
  interface
    function rm_steam_b23_temperature_f32(p, out, detail) &
         bind(c, name="rm_steam_b23_temperature_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_b23_temperature_f32
  end interface
  interface rm_steam_thermal_conductivity
    function rm_steam_thermal_conductivity(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity
    module procedure rm_steam_thermal_conductivity_u
  end interface
  interface
    function rm_steam_thermal_conductivity_f32(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_f32
  end interface
  interface rm_steam_surface_tension
    function rm_steam_surface_tension(t, out, detail) &
         bind(c, name="rm_steam_surface_tension") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_surface_tension
    module procedure rm_steam_surface_tension_u
  end interface
  interface
    function rm_steam_surface_tension_f32(t, out, detail) &
         bind(c, name="rm_steam_surface_tension_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_surface_tension_f32
  end interface
  interface rm_steam_viscosity
    function rm_steam_viscosity(rho, t, out, detail) &
         bind(c, name="rm_steam_viscosity") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_viscosity
    module procedure rm_steam_viscosity_u
  end interface
  interface
    function rm_steam_viscosity_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_viscosity_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_viscosity_f32
  end interface
  interface rm_steam_thermal_conductivity_background
    function rm_steam_thermal_conductivity_background(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_background") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_background
    module procedure rm_steam_thermal_conductivity_background_u
  end interface
  interface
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
  end interface
  interface rm_steam_saturation_pressure_slope
    function rm_steam_saturation_pressure_slope(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_slope") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_slope
    module procedure rm_steam_saturation_pressure_slope_u
  end interface
  interface
    function rm_steam_saturation_pressure_slope_f32(t, out, detail) &
         bind(c, name="rm_steam_saturation_pressure_slope_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_pressure_slope_f32
  end interface
  interface rm_steam_saturation_temperature_slope
    function rm_steam_saturation_temperature_slope(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_slope") result(status)
      import
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_slope
    module procedure rm_steam_saturation_temperature_slope_u
  end interface
  interface
    function rm_steam_saturation_temperature_slope_f32(p, out, detail) &
         bind(c, name="rm_steam_saturation_temperature_slope_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturation_temperature_slope_f32
  end interface
  interface rm_steam_vaporization_enthalpy
    function rm_steam_vaporization_enthalpy(t, out, detail) &
         bind(c, name="rm_steam_vaporization_enthalpy") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_vaporization_enthalpy
    module procedure rm_steam_vaporization_enthalpy_u
  end interface
  interface
    function rm_steam_vaporization_enthalpy_f32(t, out, detail) &
         bind(c, name="rm_steam_vaporization_enthalpy_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_vaporization_enthalpy_f32
  end interface
  interface rm_steam_region3_pt
    function rm_steam_region3_pt(p, t, out, detail) &
         bind(c, name="rm_steam_region3_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_pt
    module procedure rm_steam_region3_pt_u
  end interface
  interface
    function rm_steam_region3_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region3_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region3_pt_f32
  end interface
  interface rm_steam_saturated_liquid_region3
    function rm_steam_saturated_liquid_region3(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_region3") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_region3
    module procedure rm_steam_saturated_liquid_region3_u
  end interface
  interface
    function rm_steam_saturated_liquid_region3_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_liquid_region3_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_liquid_region3_f32
  end interface
  interface rm_steam_saturated_vapor_region3
    function rm_steam_saturated_vapor_region3(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_region3") result(status)
      import
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_region3
    module procedure rm_steam_saturated_vapor_region3_u
  end interface
  interface
    function rm_steam_saturated_vapor_region3_f32(t, out, detail) &
         bind(c, name="rm_steam_saturated_vapor_region3_f32") result(status)
      import
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_saturated_vapor_region3_f32
  end interface
  interface rm_steam_region5_thermal_coefficients
    function rm_steam_region5_thermal_coefficients(p, t, out, detail) &
         bind(c, name="rm_steam_region5_thermal_coefficients") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_thermal_coefficients
    module procedure rm_steam_region5_thermal_coefficients_u
  end interface
  interface
    function rm_steam_region5_thermal_coefficients_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region5_thermal_coefficients_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      real(c_float), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_thermal_coefficients_f32
  end interface
  interface rm_steam_region5_ph
    function rm_steam_region5_ph(p, h, out, detail) &
         bind(c, name="rm_steam_region5_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ph
    module procedure rm_steam_region5_ph_u
  end interface
  interface
    function rm_steam_region5_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_region5_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ph_f32
  end interface
  interface rm_steam_region5_ps
    function rm_steam_region5_ps(p, s, out, detail) &
         bind(c, name="rm_steam_region5_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ps
    module procedure rm_steam_region5_ps_u
  end interface
  interface
    function rm_steam_region5_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_region5_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region5_ps_f32
  end interface
  interface rm_steam_state_ph
    function rm_steam_state_ph(p, h, out, detail) &
         bind(c, name="rm_steam_state_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ph
    module procedure rm_steam_state_ph_u
  end interface
  interface
    function rm_steam_state_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_state_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ph_f32
  end interface
  interface rm_steam_state_ps
    function rm_steam_state_ps(p, s, out, detail) &
         bind(c, name="rm_steam_state_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ps
    module procedure rm_steam_state_ps_u
  end interface
  interface
    function rm_steam_state_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_state_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ps_f32
  end interface
  interface rm_steam_thermal_coefficients_pt
    function rm_steam_thermal_coefficients_pt(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_coefficients_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_coefficients_pt
    module procedure rm_steam_thermal_coefficients_pt_u
  end interface
  interface
    function rm_steam_thermal_coefficients_pt_f32(p, t, out, detail) &
         bind(c, name="rm_steam_thermal_coefficients_pt_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      real(c_float), intent(out) :: out(3)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_coefficients_pt_f32
  end interface
  interface rm_steam_quality_ph
    function rm_steam_quality_ph(p, h, out, detail) &
         bind(c, name="rm_steam_quality_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: h
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ph
    module procedure rm_steam_quality_ph_u
  end interface
  interface
    function rm_steam_quality_ph_f32(p, h, out, detail) &
         bind(c, name="rm_steam_quality_ph_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: h
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ph_f32
  end interface
  interface rm_steam_quality_ps
    function rm_steam_quality_ps(p, s, out, detail) &
         bind(c, name="rm_steam_quality_ps") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ps
    module procedure rm_steam_quality_ps_u
  end interface
  interface
    function rm_steam_quality_ps_f32(p, s, out, detail) &
         bind(c, name="rm_steam_quality_ps_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: s
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_quality_ps_f32
  end interface
  interface rm_steam_wet_properties_px
    function rm_steam_wet_properties_px(p, x, out, detail) &
         bind(c, name="rm_steam_wet_properties_px") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: x
      real(c_double), intent(out) :: out(4)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_wet_properties_px
    module procedure rm_steam_wet_properties_px_u
  end interface
  interface
    function rm_steam_wet_properties_px_f32(p, x, out, detail) &
         bind(c, name="rm_steam_wet_properties_px_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: x
      real(c_float), intent(out) :: out(4)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_wet_properties_px_f32
  end interface
  interface rm_steam_thermal_conductivity_rho_t
    function rm_steam_thermal_conductivity_rho_t(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_rho_t") result(status)
      import
      real(c_double), value :: rho
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_rho_t
    module procedure rm_steam_thermal_conductivity_rho_t_u
  end interface
  interface
    function rm_steam_thermal_conductivity_rho_t_f32(rho, t, out, detail) &
         bind(c, name="rm_steam_thermal_conductivity_rho_t_f32") result(status)
      import
      real(c_float), value :: rho
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_thermal_conductivity_rho_t_f32
  end interface
  interface rm_steam_region2_metastable
    function rm_steam_region2_metastable(p, t, out, detail) &
         bind(c, name="rm_steam_region2_metastable") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_metastable
    module procedure rm_steam_region2_metastable_u
  end interface
  interface
    function rm_steam_region2_metastable_f32(p, t, out, detail) &
         bind(c, name="rm_steam_region2_metastable_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: t
      type(rm_steam_state_f32), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_region2_metastable_f32
  end interface
  interface rm_steam_dielectric_constant
    function rm_steam_dielectric_constant(t, rho, out, detail) &
         bind(c, name="rm_steam_dielectric_constant") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: rho
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_dielectric_constant
    module procedure rm_steam_dielectric_constant_u
  end interface
  interface
    function rm_steam_dielectric_constant_f32(t, rho, out, detail) &
         bind(c, name="rm_steam_dielectric_constant_f32") result(status)
      import
      real(c_float), value :: t
      real(c_float), value :: rho
      real(c_float), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_dielectric_constant_f32
  end interface
  interface rm_steam_refractive_index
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
    module procedure rm_steam_refractive_index_u
  end interface
  interface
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
    function c_surface_tension_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
         out_grad, detail) bind(c, name="rm_steam_surface_tension_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_surface_tension_propagate
    function c_saturation_pressure_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
         out_grad, detail) bind(c, name="rm_steam_saturation_pressure_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturation_pressure_propagate
    function c_saturation_temperature_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
         out_grad, detail) bind(c, name="rm_steam_saturation_temperature_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturation_temperature_propagate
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
  ! BEGIN GENERATED c_interfaces (tools/fortran/gen_uncertain.py)
  interface
    function c_b23_pressure_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_b23_pressure_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_b23_pressure_propagate
    function c_b23_temperature_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_b23_temperature_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_b23_temperature_propagate
    function c_dielectric_constant_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_dielectric_constant_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_dielectric_constant_propagate
    function c_refractive_index_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_refractive_index_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_refractive_index_propagate
    function c_quality_ph_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_quality_ph_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_quality_ph_propagate
    function c_quality_ps_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_quality_ps_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_quality_ps_propagate
    function c_region1_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region1_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region1_propagate
    function c_region2_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region2_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region2_propagate
    function c_region3_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region3_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region3_propagate
    function c_region2_metastable_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region2_metastable_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region2_metastable_propagate
    function c_region3_pt_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region3_pt_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region3_pt_propagate
    function c_region5_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region5_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region5_propagate
    function c_region5_ph_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region5_ph_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region5_ph_propagate
    function c_region5_ps_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region5_ps_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region5_ps_propagate
    function c_region5_thermal_coefficients_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_region5_thermal_coefficients_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_region5_thermal_coefficients_propagate
    function c_saturated_liquid_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturated_liquid_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturated_liquid_propagate
    function c_saturated_liquid_region3_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturated_liquid_region3_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturated_liquid_region3_propagate
    function c_saturated_vapor_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturated_vapor_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturated_vapor_propagate
    function c_saturated_vapor_region3_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturated_vapor_region3_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturated_vapor_region3_propagate
    function c_saturation_pressure_slope_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturation_pressure_slope_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturation_pressure_slope_propagate
    function c_saturation_temperature_slope_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_saturation_temperature_slope_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_saturation_temperature_slope_propagate
    function c_state_ph_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_state_ph_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_state_ph_propagate
    function c_state_ps_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_state_ps_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_state_ps_propagate
    function c_state_pt_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_state_pt_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_state_pt_propagate
    function c_thermal_coefficients_pt_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_thermal_coefficients_pt_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_thermal_coefficients_pt_propagate
    function c_thermal_conductivity_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_thermal_conductivity_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_thermal_conductivity_propagate
    function c_thermal_conductivity_background_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_thermal_conductivity_background_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_thermal_conductivity_background_propagate
    function c_thermal_conductivity_rho_t_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_thermal_conductivity_rho_t_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_thermal_conductivity_rho_t_propagate
    function c_vaporization_enthalpy_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_vaporization_enthalpy_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_vaporization_enthalpy_propagate
    function c_viscosity_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_viscosity_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_viscosity_propagate
    function c_wet_properties_px_propagate(value, std_dev, corr, out_value, out_std_dev, &
         out_note, out_grad, detail) &
         bind(c, name="rm_steam_wet_properties_px_propagate") result(status)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_wet_properties_px_propagate
  end interface
  ! END GENERATED c_interfaces

  !> Count, failed rows, mean, deviation, smallest and largest value of one set of rows (the
  !> rm_steam_summary of the C library). mean is NaN when no row has a value; variance and std_dev
  !> are NaN with fewer than two values; has_min and has_max are 0 when there is no value.
  !> state is private to the library (the merge reads it).
  type, bind(c) :: steam_summary
    integer(c_size_t) :: size = 0
    integer(c_int64_t) :: count = 0, failed = 0
    real(c_double) :: mean = 0, variance = 0, std_dev = 0
    integer(c_int32_t) :: has_min = 0, has_max = 0
    integer(c_int64_t) :: min_row = 0
    real(c_double) :: min = 0
    integer(c_int64_t) :: max_row = 0
    real(c_double) :: max = 0
    integer(c_int64_t) :: state(12) = 0
  end type steam_summary

  !> The statistics of one bulk call, made by the library inside the call. summary is the
  !> statistics of the asked result column; limits(k), below(k) and at_or_above(k) are the counts
  !> of rows below and at or above limit k; bin_counts, hist_below and hist_above are the
  !> histogram; groups(g + 1) is the summary of group g. steam_stats_merge joins two of them.
  type :: steam_statistics
    type(steam_summary) :: summary
    real(c_double), allocatable :: limits(:)
    integer(c_int64_t), allocatable :: below(:), at_or_above(:)
    integer :: bins = 0
    real(c_double) :: low = 0, high = 0
    integer(c_int64_t), allocatable :: bin_counts(:)
    integer(c_int64_t) :: hist_below = 0, hist_above = 0
    type(steam_summary), allocatable :: groups(:)
    integer :: column = 1
    integer(c_int64_t) :: first_row = 0
  end type steam_statistics

  !> The pair states, the ionization constant, the neutral pH, the property by code or by name,
  !> the two pressures at (t, s), the function count and the summary merge of the C library.
  interface
    function rm_steam_state_px(p, x, out, detail) &
         bind(c, name="rm_steam_state_px") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: x
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_px
    function rm_steam_state_tx(t, x, out, detail) &
         bind(c, name="rm_steam_state_tx") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: x
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_tx
    function rm_steam_state_tv(t, v, out, detail) &
         bind(c, name="rm_steam_state_tv") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: v
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_tv
    function rm_steam_state_trho(t, rho, out, detail) &
         bind(c, name="rm_steam_state_trho") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: rho
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_trho
    function rm_steam_state_pv(p, v, out, detail) &
         bind(c, name="rm_steam_state_pv") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: v
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_pv
    function rm_steam_state_hs(h, s, out, detail) &
         bind(c, name="rm_steam_state_hs") result(status)
      import
      real(c_double), value :: h
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_hs
    function rm_steam_state_ts(t, s, out, detail) &
         bind(c, name="rm_steam_state_ts") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: s
      type(rm_steam_state), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_state_ts
    function rm_steam_ionization_pkw(t, rho, out, detail) &
         bind(c, name="rm_steam_ionization_pkw") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: rho
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_ionization_pkw
    function rm_steam_ionization_pkw_pt(p, t, out, detail) &
         bind(c, name="rm_steam_ionization_pkw_pt") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_ionization_pkw_pt
    function rm_steam_ionization_pkw_saturated_liquid(t, out, detail) &
         bind(c, name="rm_steam_ionization_pkw_saturated_liquid") result(status)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_ionization_pkw_saturated_liquid
    function rm_steam_neutral_ph(p, t, out, detail) &
         bind(c, name="rm_steam_neutral_ph") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_neutral_ph
    function rm_steam_pressures_ts(t, s, out, detail) &
         bind(c, name="rm_steam_pressures_ts") result(status)
      import
      real(c_double), value :: t
      real(c_double), value :: s
      real(c_double), intent(out) :: out(2)
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_pressures_ts
    function rm_steam_property(output, input1, value1, input2, value2, out, detail) &
         bind(c, name="rm_steam_property") result(status)
      import
      integer(c_int32_t), value :: output, input1, input2
      real(c_double), value :: value1, value2
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_steam_property
    function c_property_text(output, input1, value1, input2, value2, out, detail) &
         bind(c, name="rm_steam_property_text") result(status)
      import
      character(kind=c_char), dimension(*), intent(in) :: output, input1, input2
      real(c_double), value :: value1, value2
      real(c_double), intent(out) :: out
      type(rm_steam_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_property_text
    function rm_steam_function_count() bind(c, name="rm_steam_function_count") result(n)
      import :: c_int32_t
      integer(c_int32_t) :: n
    end function rm_steam_function_count
    function rm_steam_summary_merge(target, other) bind(c, name="rm_steam_summary_merge") result(code)
      import :: c_int32_t, steam_summary
      type(steam_summary), intent(inout) :: target
      type(steam_summary), intent(in) :: other
      integer(c_int32_t) :: code
    end function rm_steam_summary_merge
  end interface

  type, bind(c) :: c_stats
    integer(c_size_t) :: size, column
    integer(c_int64_t) :: first_row
    type(steam_summary) :: summary
    integer(c_size_t) :: n_limits
    type(c_ptr) :: limits, below, at_or_above
    integer(c_size_t) :: bins
    real(c_double) :: low, high
    type(c_ptr) :: bin_counts
    integer(c_int64_t) :: hist_below, hist_above
    integer(c_size_t) :: n_groups
    type(c_ptr) :: group_ids
    integer(c_size_t) :: n_group_ids
    type(c_ptr) :: groups
  end type c_stats

  interface
    function c_function_id(name) bind(c, name="rm_steam_function_id") result(id)
      import :: c_char, c_int32_t
      character(kind=c_char), dimension(*), intent(in) :: name
      integer(c_int32_t) :: id
    end function c_function_id
    function c_function_shape(id, n_in, n_out) bind(c, name="rm_steam_function_shape") result(code)
      import :: c_int32_t, c_size_t
      integer(c_int32_t), value :: id
      integer(c_size_t), intent(out) :: n_in, n_out
      integer(c_int32_t) :: code
    end function c_function_shape
    function c_call_batch(id, rows, inputs, input_lens, outputs, row_status) &
        bind(c, name="rm_steam_call_batch") result(code)
      import :: c_int32_t, c_size_t, c_ptr
      integer(c_int32_t), value :: id
      integer(c_size_t), value :: rows
      type(c_ptr), dimension(*), intent(in) :: inputs
      integer(c_size_t), dimension(*), intent(in) :: input_lens
      type(c_ptr), dimension(*), intent(in) :: outputs
      integer(c_int32_t), dimension(*), intent(inout) :: row_status
      integer(c_int32_t) :: code
    end function c_call_batch
    function c_call_batch_stats(id, rows, inputs, input_lens, outputs, row_status, stats) &
        bind(c, name="rm_steam_call_batch_stats") result(code)
      import :: c_int32_t, c_size_t, c_ptr, c_stats
      integer(c_int32_t), value :: id
      integer(c_size_t), value :: rows
      type(c_ptr), dimension(*), intent(in) :: inputs
      integer(c_size_t), dimension(*), intent(in) :: input_lens
      type(c_ptr), dimension(*), intent(in) :: outputs
      integer(c_int32_t), dimension(*), intent(inout) :: row_status
      type(c_stats), intent(inout) :: stats
      integer(c_int32_t) :: code
    end function c_call_batch_stats
    function c_stats_merge(target, other) bind(c, name="rm_steam_stats_merge") result(code)
      import :: c_int32_t, c_stats
      type(c_stats), intent(inout) :: target
      type(c_stats), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_stats_merge
  end interface

  integer, save :: bulk_call_count = 0



contains

  !> Surface tension with an uncertain temperature (plain: rm_steam_surface_tension).
  function rm_steam_surface_tension_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_one(1, t, out, detail, corr)
  end function rm_steam_surface_tension_u

  !> Saturation pressure with an uncertain temperature.
  function rm_steam_saturation_pressure_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_one(2, t, out, detail, corr)
  end function rm_steam_saturation_pressure_u

  !> Saturation temperature with an uncertain pressure.
  function rm_steam_saturation_temperature_u(p, out, detail, corr) result(status)
    type(measured), intent(in) :: p
    type(measured_out), intent(out) :: out
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_one(3, p, out, detail, corr)
  end function rm_steam_saturation_temperature_u

  !> The shared call of the uncertain forms: n inputs, m outputs, the row-major correlation matrix.
  function propagate_n(which, m, names, x, out, detail, corr) result(status)
    integer, intent(in) :: which, m
    character(len=*), intent(in) :: names(:)
    type(measured), intent(in) :: x(:)
    type(measured_out), intent(inout) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: c(size(x) * size(x))
    real(c_double) :: v(size(x)), u(size(x)), ov(10), ou(10), g(30)
    integer(c_int32_t) :: note(10)
    type(c_ptr) :: cp
    integer :: n, i, j, k, pos
    n = size(x)
    if (size(out) < m) then
      status = RM_STEAM_INVALID_INPUT
      return
    end if
    cp = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= n .or. size(corr, 2) /= n) then
        status = RM_STEAM_INVALID_INPUT
        return
      end if
      do i = 1, n
        do j = 1, n
          c((i - 1) * n + j) = corr(i, j)
        end do
      end do
      cp = c_loc(c)
    end if
    v = x%value
    u = x%std_dev
    status = call_propagate(which, v, u, cp, ov, ou, note, g, detail)
    if (status /= 0) return
    do k = 1, m
      out(k)%value = ov(k)
      out(k)%std_dev = ou(k)
      out(k)%gradient = 0
      out(k)%gradient(1:n) = g((k - 1) * n + 1:k * n)
      out(k)%note = note(k)
      pos = int(note(k) / 256_c_int32_t)
      out(k)%input = names(1)
      if (pos >= 1 .and. pos <= n) out(k)%input = names(pos)
    end do
  end function propagate_n

  function propagate_one(which, x, out, detail, corr) result(status)
    integer, intent(in) :: which
    type(measured), intent(in) :: x
    type(measured_out), intent(out) :: out
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: c(1, 1)
    real(c_double) :: v(1), u(1), ov(1), ou(1), g(1)
    integer(c_int32_t) :: note(1)
    type(c_ptr) :: cp
    cp = c_null_ptr
    if (present(corr)) then
      c(1, 1) = corr(1, 1)
      cp = c_loc(c)
    end if
    v(1) = x%value
    u(1) = x%std_dev
    select case (which)
    case (1)
      status = c_surface_tension_propagate(v, u, cp, ov, ou, note, g, detail)
      out%input = "t"
    case (2)
      status = c_saturation_pressure_propagate(v, u, cp, ov, ou, note, g, detail)
      out%input = "t"
    case default
      status = c_saturation_temperature_propagate(v, u, cp, ov, ou, note, g, detail)
      out%input = "p"
    end select
    if (status /= 0) return
    out%value = ov(1)
    out%std_dev = ou(1)
    out%gradient(1) = g(1)
    out%note = note(1)
  end function propagate_one
  ! BEGIN GENERATED functions (tools/fortran/gen_uncertain.py)

  !> b23_pressure with uncertain inputs (plain: rm_steam_b23_pressure); out has 1 element(s).
  function rm_steam_b23_pressure_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(1, 1, [character(len=8) :: "t"], [t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_b23_pressure_u

  !> b23_temperature with uncertain inputs (plain: rm_steam_b23_temperature); out has 1 element(s).
  function rm_steam_b23_temperature_u(p, out, detail, corr) result(status)
    type(measured), intent(in) :: p
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(2, 1, [character(len=8) :: "p"], [p], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_b23_temperature_u

  !> dielectric_constant with uncertain inputs (plain: rm_steam_dielectric_constant); out has 1 element(s).
  function rm_steam_dielectric_constant_u(t, rho, out, detail, corr) result(status)
    type(measured), intent(in) :: t, rho
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(3, 1, [character(len=8) :: "t", "rho"], [t, rho], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_dielectric_constant_u

  !> refractive_index with uncertain inputs (plain: rm_steam_refractive_index); out has 1 element(s).
  function rm_steam_refractive_index_u(t, rho, wavelength, out, detail, corr) result(status)
    type(measured), intent(in) :: t, rho, wavelength
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(4, 1, [character(len=10) :: "t", "rho", "wavelength"], [t, rho, wavelength], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_refractive_index_u

  !> quality_ph with uncertain inputs (plain: rm_steam_quality_ph); out has 1 element(s).
  function rm_steam_quality_ph_u(p, h, out, detail, corr) result(status)
    type(measured), intent(in) :: p, h
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(5, 1, [character(len=8) :: "p", "h"], [p, h], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_quality_ph_u

  !> quality_ps with uncertain inputs (plain: rm_steam_quality_ps); out has 1 element(s).
  function rm_steam_quality_ps_u(p, s, out, detail, corr) result(status)
    type(measured), intent(in) :: p, s
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(6, 1, [character(len=8) :: "p", "s"], [p, s], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_quality_ps_u

  !> region1 with uncertain inputs (plain: rm_steam_region1); out has 10 element(s).
  function rm_steam_region1_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(7, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region1_u

  !> region2 with uncertain inputs (plain: rm_steam_region2); out has 10 element(s).
  function rm_steam_region2_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(8, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region2_u

  !> region3 with uncertain inputs (plain: rm_steam_region3); out has 10 element(s).
  function rm_steam_region3_u(rho, t, out, detail, corr) result(status)
    type(measured), intent(in) :: rho, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(9, 10, [character(len=8) :: "rho", "t"], [rho, t], out, detail, corr)
  end function rm_steam_region3_u

  !> region2_metastable with uncertain inputs (plain: rm_steam_region2_metastable); out has 10 element(s).
  function rm_steam_region2_metastable_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(10, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region2_metastable_u

  !> region3_pt with uncertain inputs (plain: rm_steam_region3_pt); out has 10 element(s).
  function rm_steam_region3_pt_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(11, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region3_pt_u

  !> region5 with uncertain inputs (plain: rm_steam_region5); out has 10 element(s).
  function rm_steam_region5_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(12, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region5_u

  !> region5_ph with uncertain inputs (plain: rm_steam_region5_ph); out has 10 element(s).
  function rm_steam_region5_ph_u(p, h, out, detail, corr) result(status)
    type(measured), intent(in) :: p, h
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(13, 10, [character(len=8) :: "p", "h"], [p, h], out, detail, corr)
  end function rm_steam_region5_ph_u

  !> region5_ps with uncertain inputs (plain: rm_steam_region5_ps); out has 10 element(s).
  function rm_steam_region5_ps_u(p, s, out, detail, corr) result(status)
    type(measured), intent(in) :: p, s
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(14, 10, [character(len=8) :: "p", "s"], [p, s], out, detail, corr)
  end function rm_steam_region5_ps_u

  !> region5_thermal_coefficients with uncertain inputs (plain: rm_steam_region5_thermal_coefficients); out has 3 element(s).
  function rm_steam_region5_thermal_coefficients_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(15, 3, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_region5_thermal_coefficients_u

  !> saturated_liquid with uncertain inputs (plain: rm_steam_saturated_liquid); out has 10 element(s).
  function rm_steam_saturated_liquid_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(16, 10, [character(len=8) :: "t"], [t], out, detail, corr)
  end function rm_steam_saturated_liquid_u

  !> saturated_liquid_region3 with uncertain inputs (plain: rm_steam_saturated_liquid_region3); out has 10 element(s).
  function rm_steam_saturated_liquid_region3_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(17, 10, [character(len=8) :: "t"], [t], out, detail, corr)
  end function rm_steam_saturated_liquid_region3_u

  !> saturated_vapor with uncertain inputs (plain: rm_steam_saturated_vapor); out has 10 element(s).
  function rm_steam_saturated_vapor_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(18, 10, [character(len=8) :: "t"], [t], out, detail, corr)
  end function rm_steam_saturated_vapor_u

  !> saturated_vapor_region3 with uncertain inputs (plain: rm_steam_saturated_vapor_region3); out has 10 element(s).
  function rm_steam_saturated_vapor_region3_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(19, 10, [character(len=8) :: "t"], [t], out, detail, corr)
  end function rm_steam_saturated_vapor_region3_u

  !> saturation_pressure_slope with uncertain inputs (plain: rm_steam_saturation_pressure_slope); out has 1 element(s).
  function rm_steam_saturation_pressure_slope_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(20, 1, [character(len=8) :: "t"], [t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_saturation_pressure_slope_u

  !> saturation_temperature_slope with uncertain inputs (plain: rm_steam_saturation_temperature_slope); out has 1 element(s).
  function rm_steam_saturation_temperature_slope_u(p, out, detail, corr) result(status)
    type(measured), intent(in) :: p
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(21, 1, [character(len=8) :: "p"], [p], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_saturation_temperature_slope_u

  !> state_ph with uncertain inputs (plain: rm_steam_state_ph); out has 10 element(s).
  function rm_steam_state_ph_u(p, h, out, detail, corr) result(status)
    type(measured), intent(in) :: p, h
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(22, 10, [character(len=8) :: "p", "h"], [p, h], out, detail, corr)
  end function rm_steam_state_ph_u

  !> state_ps with uncertain inputs (plain: rm_steam_state_ps); out has 10 element(s).
  function rm_steam_state_ps_u(p, s, out, detail, corr) result(status)
    type(measured), intent(in) :: p, s
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(23, 10, [character(len=8) :: "p", "s"], [p, s], out, detail, corr)
  end function rm_steam_state_ps_u

  !> state_pt with uncertain inputs (plain: rm_steam_state_pt); out has 10 element(s).
  function rm_steam_state_pt_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(24, 10, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_state_pt_u

  !> thermal_coefficients_pt with uncertain inputs (plain: rm_steam_thermal_coefficients_pt); out has 3 element(s).
  function rm_steam_thermal_coefficients_pt_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(25, 3, [character(len=8) :: "p", "t"], [p, t], out, detail, corr)
  end function rm_steam_thermal_coefficients_pt_u

  !> thermal_conductivity with uncertain inputs (plain: rm_steam_thermal_conductivity); out has 1 element(s).
  function rm_steam_thermal_conductivity_u(p, t, out, detail, corr) result(status)
    type(measured), intent(in) :: p, t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(26, 1, [character(len=8) :: "p", "t"], [p, t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_thermal_conductivity_u

  !> thermal_conductivity_background with uncertain inputs (plain: rm_steam_thermal_conductivity_background); out has 1 element(s).
  function rm_steam_thermal_conductivity_background_u(rho, t, out, detail, corr) result(status)
    type(measured), intent(in) :: rho, t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(27, 1, [character(len=8) :: "rho", "t"], [rho, t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_thermal_conductivity_background_u

  !> thermal_conductivity_rho_t with uncertain inputs (plain: rm_steam_thermal_conductivity_rho_t); out has 1 element(s).
  function rm_steam_thermal_conductivity_rho_t_u(rho, t, out, detail, corr) result(status)
    type(measured), intent(in) :: rho, t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(28, 1, [character(len=8) :: "rho", "t"], [rho, t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_thermal_conductivity_rho_t_u

  !> vaporization_enthalpy with uncertain inputs (plain: rm_steam_vaporization_enthalpy); out has 1 element(s).
  function rm_steam_vaporization_enthalpy_u(t, out, detail, corr) result(status)
    type(measured), intent(in) :: t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(29, 1, [character(len=8) :: "t"], [t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_vaporization_enthalpy_u

  !> viscosity with uncertain inputs (plain: rm_steam_viscosity); out has 1 element(s).
  function rm_steam_viscosity_u(rho, t, out, detail, corr) result(status)
    type(measured), intent(in) :: rho, t
    type(measured_out), intent(out) :: out
    type(measured_out) :: tmp(1)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(30, 1, [character(len=8) :: "rho", "t"], [rho, t], tmp, detail, corr)
    if (status == 0) out = tmp(1)
  end function rm_steam_viscosity_u

  !> wet_properties_px with uncertain inputs (plain: rm_steam_wet_properties_px); out has 4 element(s).
  function rm_steam_wet_properties_px_u(p, x, out, detail, corr) result(status)
    type(measured), intent(in) :: p, x
    type(measured_out), intent(out) :: out(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    status = propagate_n(31, 4, [character(len=8) :: "p", "x"], [p, x], out, detail, corr)
  end function rm_steam_wet_properties_px_u

  function call_propagate(which, v, u, cp, ov, ou, note, g, detail) result(status)
    integer, intent(in) :: which
    real(c_double), intent(in) :: v(:), u(:)
    type(c_ptr), intent(in) :: cp
    real(c_double), intent(out) :: ov(10), ou(10), g(30)
    integer(c_int32_t), intent(out) :: note(10)
    type(rm_steam_error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    select case (which)
    case (1)
      status = c_b23_pressure_propagate(v, u, cp, ov, ou, note, g, detail)
    case (2)
      status = c_b23_temperature_propagate(v, u, cp, ov, ou, note, g, detail)
    case (3)
      status = c_dielectric_constant_propagate(v, u, cp, ov, ou, note, g, detail)
    case (4)
      status = c_refractive_index_propagate(v, u, cp, ov, ou, note, g, detail)
    case (5)
      status = c_quality_ph_propagate(v, u, cp, ov, ou, note, g, detail)
    case (6)
      status = c_quality_ps_propagate(v, u, cp, ov, ou, note, g, detail)
    case (7)
      status = c_region1_propagate(v, u, cp, ov, ou, note, g, detail)
    case (8)
      status = c_region2_propagate(v, u, cp, ov, ou, note, g, detail)
    case (9)
      status = c_region3_propagate(v, u, cp, ov, ou, note, g, detail)
    case (10)
      status = c_region2_metastable_propagate(v, u, cp, ov, ou, note, g, detail)
    case (11)
      status = c_region3_pt_propagate(v, u, cp, ov, ou, note, g, detail)
    case (12)
      status = c_region5_propagate(v, u, cp, ov, ou, note, g, detail)
    case (13)
      status = c_region5_ph_propagate(v, u, cp, ov, ou, note, g, detail)
    case (14)
      status = c_region5_ps_propagate(v, u, cp, ov, ou, note, g, detail)
    case (15)
      status = c_region5_thermal_coefficients_propagate(v, u, cp, ov, ou, note, g, detail)
    case (16)
      status = c_saturated_liquid_propagate(v, u, cp, ov, ou, note, g, detail)
    case (17)
      status = c_saturated_liquid_region3_propagate(v, u, cp, ov, ou, note, g, detail)
    case (18)
      status = c_saturated_vapor_propagate(v, u, cp, ov, ou, note, g, detail)
    case (19)
      status = c_saturated_vapor_region3_propagate(v, u, cp, ov, ou, note, g, detail)
    case (20)
      status = c_saturation_pressure_slope_propagate(v, u, cp, ov, ou, note, g, detail)
    case (21)
      status = c_saturation_temperature_slope_propagate(v, u, cp, ov, ou, note, g, detail)
    case (22)
      status = c_state_ph_propagate(v, u, cp, ov, ou, note, g, detail)
    case (23)
      status = c_state_ps_propagate(v, u, cp, ov, ou, note, g, detail)
    case (24)
      status = c_state_pt_propagate(v, u, cp, ov, ou, note, g, detail)
    case (25)
      status = c_thermal_coefficients_pt_propagate(v, u, cp, ov, ou, note, g, detail)
    case (26)
      status = c_thermal_conductivity_propagate(v, u, cp, ov, ou, note, g, detail)
    case (27)
      status = c_thermal_conductivity_background_propagate(v, u, cp, ov, ou, note, g, detail)
    case (28)
      status = c_thermal_conductivity_rho_t_propagate(v, u, cp, ov, ou, note, g, detail)
    case (29)
      status = c_vaporization_enthalpy_propagate(v, u, cp, ov, ou, note, g, detail)
    case (30)
      status = c_viscosity_propagate(v, u, cp, ov, ou, note, g, detail)
    case (31)
      status = c_wet_properties_px_propagate(v, u, cp, ov, ou, note, g, detail)
    case default
      status = RM_STEAM_INVALID_INPUT
    end select
  end function call_propagate
  ! END GENERATED functions

  !> The text of the note of an output: "" when all is normal, "near_limit: <input>" or
  !> "unavailable: <reason>".
  function steam_note_text(out) result(text)
    type(measured_out), intent(in) :: out
    character(len=:), allocatable :: text
    select case (iand(out%note, 255_c_int32_t))
    case (RM_STEAM_NOTE_NEAR_LIMIT)
      text = "near_limit: " // trim(out%input)
    case (RM_STEAM_NOTE_UNAVAILABLE)
      text = "unavailable: the output jumps across a seam near input " // trim(out%input)
    case default
      text = ""
    end select
  end function steam_note_text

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

  !> The reason text of an error detail; "-" when none. A bad std_dev names std_dev here.
  function steam_reason(detail) result(name)
    type(rm_steam_error_detail), intent(in) :: detail
    character(len=:), allocatable :: name
    integer :: i
    name = ""
    do i = 1, size(detail%reason)
      if (detail%reason(i) == c_null_char) exit
      name = name // detail%reason(i)
    end do
    if (len(name) == 0) name = "-"
  end function steam_reason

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


  !> Number of calls of the bulk entry of the C library made by steam_bulk so far.
  function steam_bulk_calls() result(n)
    integer :: n
    n = bulk_call_count
  end function steam_bulk_calls

  !> One call for a whole column. inputs(:, i) is input i; input_lens(i) is its length (rows, or 1
  !> for one value used in every row; only the first input_lens(i) entries are read). outputs(:, k)
  !> is result k (rows entries each); status(:) has one code per row (0 good, 1 invalid_input,
  !> 2 out_of_range, 3 no_value; a bad row has NaN results). The result is 0, -1 unknown function,
  !> -2 wrong number of columns, -3 length not rows and not 1.
  !>
  !> Statistics (optional arguments; with none of them the call is the plain call): summary = .true.
  !> asks for the statistics of result column `column` (1 is the first); limits(:) counts rows below
  !> and at or above each limit (at most 16); histogram = [low, high, bins]; groups(:) holds one
  !> group number (0 to 63) for each row of the file, indexed by first_row + row (first_row is the
  !> file row of row 1, default 0); values = .false. stores no result column (outputs is not
  !> written and its shape is not checked). The library makes the statistics inside the one call and
  !> they come back in `stats` (type steam_statistics). Statistics asked for with no `stats`
  !> argument give -4. Unknown names of an option are a compile error. steam_stats_merge joins two.
  function steam_bulk(name, inputs, input_lens, outputs, status, summary, limits, histogram, &
      groups, values, column, first_row, stats) result(code)
    character(len=*), intent(in) :: name
    logical, intent(in), optional :: summary, values
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int32_t), intent(in), optional :: groups(:)
    integer, intent(in), optional :: column
    integer(c_int64_t), intent(in), optional :: first_row
    type(steam_statistics), intent(out), optional :: stats
    real(c_double), intent(in), target :: inputs(:, :)
    integer, intent(in) :: input_lens(:)
    real(c_double), intent(inout), target :: outputs(:, :)
    integer(c_int32_t), intent(inout), target :: status(:)
    integer :: code
    integer(c_int32_t) :: id
    integer(c_size_t) :: n_in, n_out, lens(16)
    type(c_ptr) :: in_ptr(16), out_ptr(16)
    real(c_double), target :: dummy(1)
    integer(c_int32_t), target :: dummy_status(1)
    integer :: i, rows
    logical :: wanted, keep
    keep = .true.
    if (present(values)) keep = values
    wanted = .not. keep .or. present(limits) .or. present(histogram) .or. present(groups)
    if (present(summary)) wanted = wanted .or. summary
    dummy = 0.0_c_double
    dummy_status = 0_c_int32_t
    rows = size(status)
    id = c_function_id(trim(name)//c_null_char)
    if (id < 0) then
      code = -1
      return
    end if
    if (c_function_shape(id, n_in, n_out) /= 0 .or. n_in > 16 .or. n_out > 16) then
      code = -1
      return
    end if
    if (wanted .and. .not. present(stats)) then
      code = -4
      return
    end if
    if (size(inputs, 2) /= int(n_in) .or. size(input_lens) /= int(n_in) &
        .or. (keep .and. (size(outputs, 2) /= int(n_out) .or. size(outputs, 1) /= rows))) then
      code = -2
      return
    end if
    do i = 1, int(n_in)
      lens(i) = int(input_lens(i), c_size_t)
      if (input_lens(i) <= 0 .or. input_lens(i) > size(inputs, 1)) then
        in_ptr(i) = c_loc(dummy)
        if (input_lens(i) < 0 .or. input_lens(i) > size(inputs, 1)) then
          code = -3
          return
        end if
      else
        in_ptr(i) = c_loc(inputs(1, i))
      end if
    end do
    do i = 1, int(n_out)
      if (.not. keep) then
        out_ptr(i) = c_null_ptr
      else if (rows == 0) then
        out_ptr(i) = c_loc(dummy)
      else
        out_ptr(i) = c_loc(outputs(1, i))
      end if
    end do
    bulk_call_count = bulk_call_count + 1
    if (wanted) then
      code = stats_call(id, rows, in_ptr, lens, out_ptr, status, dummy_status, limits, &
          histogram, groups, column, first_row, stats)
      return
    end if
    if (rows == 0) then
      code = int(c_call_batch(id, 0_c_size_t, in_ptr, lens, out_ptr, dummy_status))
    else
      code = int(c_call_batch(id, int(rows, c_size_t), in_ptr, lens, out_ptr, status))
    end if
  end function steam_bulk

  !> The bulk call with statistics: fills `stats` from the C structure the library fills.
  function stats_call(id, rows, in_ptr, lens, out_ptr, status, dummy_status, limits, histogram, &
      groups, column, first_row, stats) result(code)
    integer(c_int32_t), intent(in) :: id
    integer, intent(in) :: rows
    type(c_ptr), intent(in) :: in_ptr(:), out_ptr(:)
    integer(c_size_t), intent(in) :: lens(:)
    integer(c_int32_t), intent(inout) :: status(:), dummy_status(:)
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int32_t), intent(in), optional, target :: groups(:)
    integer, intent(in), optional :: column
    integer(c_int64_t), intent(in), optional :: first_row
    type(steam_statistics), intent(out) :: stats
    integer :: code, n_lim, n_bins, n_grp
    type(c_stats), target :: cs
    real(c_double), target :: lim(16)
    integer(c_int64_t), target :: below(16), above(16)
    integer(c_int64_t), allocatable, target :: counts(:)
    type(steam_summary), allocatable, target :: grp(:)
    integer(c_int32_t), target :: no_ids(1)
    n_lim = 0
    n_bins = 0
    n_grp = 0
    no_ids = 0_c_int32_t
    lim = 0.0_c_double
    below = 0_c_int64_t
    above = 0_c_int64_t
    if (present(limits)) then
      n_lim = size(limits)
      if (n_lim > 16) then
        code = -5
        return
      end if
      lim(1:n_lim) = limits
    end if
    if (present(histogram)) then
      if (.not. (histogram(1) < histogram(2)) .or. histogram(3) < 1.0_c_double) then
        code = -5
        return
      end if
      n_bins = nint(histogram(3))
    end if
    allocate (counts(max(n_bins, 1)), source=0_c_int64_t)
    if (present(groups)) then
      if (size(groups) > 0) n_grp = int(maxval(groups)) + 1
      if (n_grp > 64) then
        code = -5
        return
      end if
    end if
    allocate (grp(max(n_grp, 1)))
    cs%size = int(storage_size(cs) / 8, c_size_t)
    cs%column = 0
    if (present(column)) cs%column = int(max(column - 1, 0), c_size_t)
    cs%first_row = 0_c_int64_t
    if (present(first_row)) cs%first_row = first_row
    cs%n_limits = int(n_lim, c_size_t)
    cs%limits = c_loc(lim)
    cs%below = c_loc(below)
    cs%at_or_above = c_loc(above)
    cs%bins = int(n_bins, c_size_t)
    cs%low = 0.0_c_double
    cs%high = 0.0_c_double
    if (present(histogram)) then
      cs%low = histogram(1)
      cs%high = histogram(2)
    end if
    cs%bin_counts = c_loc(counts)
    cs%hist_below = 0_c_int64_t
    cs%hist_above = 0_c_int64_t
    cs%n_groups = int(n_grp, c_size_t)
    cs%n_group_ids = 0
    cs%group_ids = c_loc(no_ids)
    if (n_grp > 0) then
      cs%n_group_ids = int(size(groups), c_size_t)
      cs%group_ids = c_loc(groups(1))
    end if
    cs%groups = c_loc(grp)
    if (rows == 0) then
      code = int(c_call_batch_stats(id, 0_c_size_t, in_ptr, lens, out_ptr, dummy_status, cs))
    else
      code = int(c_call_batch_stats(id, int(rows, c_size_t), in_ptr, lens, out_ptr, status, cs))
    end if
    if (code /= 0) return
    stats%summary = cs%summary
    stats%limits = lim(1:n_lim)
    stats%below = below(1:n_lim)
    stats%at_or_above = above(1:n_lim)
    stats%bins = n_bins
    stats%low = cs%low
    stats%high = cs%high
    stats%bin_counts = counts(1:n_bins)
    stats%hist_below = cs%hist_below
    stats%hist_above = cs%hist_above
    stats%groups = grp(1:n_grp)
    stats%column = int(cs%column) + 1
    stats%first_row = cs%first_row
  end function stats_call

  !> Property by text name (for example "density", "pressure", "temperature"): the library
  !> reads the names; the three names are Fortran strings without the end mark.
  function rm_steam_property_text(output, input1, value1, input2, value2, out, detail) result(status)
    character(len=*), intent(in) :: output, input1, input2
    real(c_double), intent(in) :: value1, value2
    real(c_double), intent(out) :: out
    type(rm_steam_error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_property_text(trim(output)//c_null_char, trim(input1)//c_null_char, value1, &
         trim(input2)//c_null_char, value2, out, detail)
  end function rm_steam_property_text

  !> Joins `other` into `a`: the library adds the counts, the sums and the extremes. The shapes
  !> (limits, histogram edges and bins, groups) must be equal. The result is 0, or -5 for a
  !> different shape. The result equals the statistics of the joined input (the last bits of the
  !> mean and of the deviation can differ).
  function steam_stats_merge(a, other) result(code)
    type(steam_statistics), intent(inout), target :: a
    type(steam_statistics), intent(in), target :: other
    integer :: code
    type(c_stats), target :: ca, cb
    call link_stats(a, ca)
    call link_stats(other, cb)
    code = int(c_stats_merge(ca, cb))
    if (code /= 0) return
    a%summary = ca%summary
    a%hist_below = ca%hist_below
    a%hist_above = ca%hist_above
  end function steam_stats_merge

  subroutine link_stats(st, cs)
    type(steam_statistics), intent(in), target :: st
    type(c_stats), intent(out) :: cs
    cs%size = int(storage_size(cs) / 8, c_size_t)
    cs%column = 0
    cs%first_row = st%first_row
    cs%summary = st%summary
    cs%n_limits = int(size(st%limits), c_size_t)
    cs%limits = c_null_ptr
    cs%below = c_null_ptr
    cs%at_or_above = c_null_ptr
    if (size(st%limits) > 0) then
      cs%limits = c_loc(st%limits)
      cs%below = c_loc(st%below)
      cs%at_or_above = c_loc(st%at_or_above)
    end if
    cs%bins = int(st%bins, c_size_t)
    cs%low = st%low
    cs%high = st%high
    cs%bin_counts = c_null_ptr
    if (st%bins > 0) cs%bin_counts = c_loc(st%bin_counts)
    cs%hist_below = st%hist_below
    cs%hist_above = st%hist_above
    cs%n_groups = int(size(st%groups), c_size_t)
    cs%group_ids = c_null_ptr
    cs%n_group_ids = 0
    cs%groups = c_null_ptr
    if (size(st%groups) > 0) cs%groups = c_loc(st%groups)
  end subroutine link_stats
end module ricemath_steam
