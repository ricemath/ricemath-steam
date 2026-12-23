using System.Runtime.InteropServices;

namespace RiceMath.Steam;

/// <summary>The water and steam functions of the C library <c>ricemath_steam_capi</c>.</summary>
public static unsafe partial class Steam
{
    private const string Lib = Loader.LibraryName;

    [LibraryImport(Lib, EntryPoint = "rm_steam_region1")]
    private static partial int rm_steam_region1(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region1_f32")]
    private static partial int rm_steam_region1_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region2")]
    private static partial int rm_steam_region2(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region2_f32")]
    private static partial int rm_steam_region2_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region3")]
    private static partial int rm_steam_region3(double rho, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region3_f32")]
    private static partial int rm_steam_region3_f32(float rho, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5")]
    private static partial int rm_steam_region5(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_f32")]
    private static partial int rm_steam_region5_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_pt")]
    private static partial int rm_steam_state_pt(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_pt_f32")]
    private static partial int rm_steam_state_pt_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_liquid")]
    private static partial int rm_steam_saturated_liquid(double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_liquid_f32")]
    private static partial int rm_steam_saturated_liquid_f32(float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_vapor")]
    private static partial int rm_steam_saturated_vapor(double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_vapor_f32")]
    private static partial int rm_steam_saturated_vapor_f32(float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_pressure")]
    private static partial int rm_steam_saturation_pressure(double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_pressure_f32")]
    private static partial int rm_steam_saturation_pressure_f32(float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_temperature")]
    private static partial int rm_steam_saturation_temperature(double p, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_temperature_f32")]
    private static partial int rm_steam_saturation_temperature_f32(float p, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_b23_pressure")]
    private static partial int rm_steam_b23_pressure(double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_b23_pressure_f32")]
    private static partial int rm_steam_b23_pressure_f32(float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_b23_temperature")]
    private static partial int rm_steam_b23_temperature(double p, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_b23_temperature_f32")]
    private static partial int rm_steam_b23_temperature_f32(float p, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_surface_tension")]
    private static partial int rm_steam_surface_tension(double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_surface_tension_f32")]
    private static partial int rm_steam_surface_tension_f32(float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_viscosity")]
    private static partial int rm_steam_viscosity(double rho, double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_viscosity_f32")]
    private static partial int rm_steam_viscosity_f32(float rho, float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity_background")]
    private static partial int rm_steam_thermal_conductivity_background(double rho, double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity_background_f32")]
    private static partial int rm_steam_thermal_conductivity_background_f32(float rho, float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity")]
    private static partial int rm_steam_thermal_conductivity(double p, double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity_f32")]
    private static partial int rm_steam_thermal_conductivity_f32(float p, float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity_rho_t")]
    private static partial int rm_steam_thermal_conductivity_rho_t(double rho, double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_conductivity_rho_t_f32")]
    private static partial int rm_steam_thermal_conductivity_rho_t_f32(float rho, float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region2_metastable")]
    private static partial int rm_steam_region2_metastable(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region2_metastable_f32")]
    private static partial int rm_steam_region2_metastable_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_dielectric_constant")]
    private static partial int rm_steam_dielectric_constant(double t, double rho, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_dielectric_constant_f32")]
    private static partial int rm_steam_dielectric_constant_f32(float t, float rho, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_refractive_index")]
    private static partial int rm_steam_refractive_index(double t, double rho, double wavelength, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_refractive_index_f32")]
    private static partial int rm_steam_refractive_index_f32(float t, float rho, float wavelength, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region_of")]
    private static partial int rm_steam_region_of(double p, double t, out int output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region_of_f32")]
    private static partial int rm_steam_region_of_f32(float p, float t, out int output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_pressure_slope")]
    private static partial int rm_steam_saturation_pressure_slope(double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_pressure_slope_f32")]
    private static partial int rm_steam_saturation_pressure_slope_f32(float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_temperature_slope")]
    private static partial int rm_steam_saturation_temperature_slope(double p, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturation_temperature_slope_f32")]
    private static partial int rm_steam_saturation_temperature_slope_f32(float p, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_vaporization_enthalpy")]
    private static partial int rm_steam_vaporization_enthalpy(double t, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_vaporization_enthalpy_f32")]
    private static partial int rm_steam_vaporization_enthalpy_f32(float t, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region3_pt")]
    private static partial int rm_steam_region3_pt(double p, double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region3_pt_f32")]
    private static partial int rm_steam_region3_pt_f32(float p, float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_liquid_region3")]
    private static partial int rm_steam_saturated_liquid_region3(double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_liquid_region3_f32")]
    private static partial int rm_steam_saturated_liquid_region3_f32(float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_vapor_region3")]
    private static partial int rm_steam_saturated_vapor_region3(double t, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_saturated_vapor_region3_f32")]
    private static partial int rm_steam_saturated_vapor_region3_f32(float t, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_thermal_coefficients")]
    private static partial int rm_steam_region5_thermal_coefficients(double p, double t, double* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_thermal_coefficients_f32")]
    private static partial int rm_steam_region5_thermal_coefficients_f32(float p, float t, float* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_ph")]
    private static partial int rm_steam_region5_ph(double p, double h, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_ph_f32")]
    private static partial int rm_steam_region5_ph_f32(float p, float h, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_ps")]
    private static partial int rm_steam_region5_ps(double p, double s, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_region5_ps_f32")]
    private static partial int rm_steam_region5_ps_f32(float p, float s, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_ph")]
    private static partial int rm_steam_state_ph(double p, double h, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_ph_f32")]
    private static partial int rm_steam_state_ph_f32(float p, float h, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_ps")]
    private static partial int rm_steam_state_ps(double p, double s, out NativeState output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_state_ps_f32")]
    private static partial int rm_steam_state_ps_f32(float p, float s, out NativeStateF32 output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_coefficients_pt")]
    private static partial int rm_steam_thermal_coefficients_pt(double p, double t, double* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_thermal_coefficients_pt_f32")]
    private static partial int rm_steam_thermal_coefficients_pt_f32(float p, float t, float* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_quality_ph")]
    private static partial int rm_steam_quality_ph(double p, double h, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_quality_ph_f32")]
    private static partial int rm_steam_quality_ph_f32(float p, float h, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_quality_ps")]
    private static partial int rm_steam_quality_ps(double p, double s, out double output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_quality_ps_f32")]
    private static partial int rm_steam_quality_ps_f32(float p, float s, out float output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_wet_properties_px")]
    private static partial int rm_steam_wet_properties_px(double p, double x, double* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_wet_properties_px_f32")]
    private static partial int rm_steam_wet_properties_px_f32(float p, float x, float* output, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_steam_version")]
    private static partial IntPtr rm_steam_version();

    /// <summary>Gives the version of the C library.</summary>
    public static string Version()
    {
        Loader.Ensure();
        return Marshal.PtrToStringUTF8(rm_steam_version()) ?? string.Empty;
    }

    private static Region ToRegion(int code) => code switch
    {
        1 => Region.Liquid,
        2 => Region.Steam,
        3 => Region.DenseFluid,
        5 => Region.HighTemperatureSteam,
        _ => throw new SteamException(ErrorKind.UnknownError, -1, string.Empty),
    };

    private static void Check(int code, ref NativeDetail detail)
    {
        if (code != 0)
        {
            throw SteamException.FromNative(code, in detail);
        }
    }

    /// <summary>Calls <c>rm_steam_region1</c>.</summary>
    public static State Region1(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region1(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region1_f32</c>.</summary>
    public static StateF32 Region1(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region1_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region2</c>.</summary>
    public static State Region2(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region2(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region2_f32</c>.</summary>
    public static StateF32 Region2(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region2_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region3</c>.</summary>
    public static State Region3(double rho, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region3(rho, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region3_f32</c>.</summary>
    public static StateF32 Region3(float rho, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region3_f32(rho, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5</c>.</summary>
    public static State Region5(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5_f32</c>.</summary>
    public static StateF32 Region5(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_pt</c>.</summary>
    public static State StatePt(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_pt(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_pt_f32</c>.</summary>
    public static StateF32 StatePt(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_pt_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_liquid</c>.</summary>
    public static State SaturatedLiquid(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_liquid(t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_liquid_f32</c>.</summary>
    public static StateF32 SaturatedLiquid(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_liquid_f32(t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_vapor</c>.</summary>
    public static State SaturatedVapor(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_vapor(t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_vapor_f32</c>.</summary>
    public static StateF32 SaturatedVapor(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_vapor_f32(t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturation_pressure</c>.</summary>
    public static double SaturationPressure(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_pressure(t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_pressure_f32</c>.</summary>
    public static float SaturationPressure(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_pressure_f32(t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_temperature</c>.</summary>
    public static double SaturationTemperature(double p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_temperature(p, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_temperature_f32</c>.</summary>
    public static float SaturationTemperature(float p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_temperature_f32(p, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_b23_pressure</c>.</summary>
    public static double B23Pressure(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_b23_pressure(t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_b23_pressure_f32</c>.</summary>
    public static float B23Pressure(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_b23_pressure_f32(t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_b23_temperature</c>.</summary>
    public static double B23Temperature(double p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_b23_temperature(p, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_b23_temperature_f32</c>.</summary>
    public static float B23Temperature(float p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_b23_temperature_f32(p, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_surface_tension</c>.</summary>
    public static double SurfaceTension(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_surface_tension(t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_surface_tension_f32</c>.</summary>
    public static float SurfaceTension(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_surface_tension_f32(t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_viscosity</c>.</summary>
    public static double Viscosity(double rho, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_viscosity(rho, t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_viscosity_f32</c>.</summary>
    public static float Viscosity(float rho, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_viscosity_f32(rho, t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity_background</c>.</summary>
    public static double ThermalConductivityBackground(double rho, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity_background(rho, t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity_background_f32</c>.</summary>
    public static float ThermalConductivityBackground(float rho, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity_background_f32(rho, t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity</c>.</summary>
    public static double ThermalConductivity(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity(p, t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity_f32</c>.</summary>
    public static float ThermalConductivity(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity_f32(p, t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity_rho_t</c>.</summary>
    public static double ThermalConductivityRhoT(double rho, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity_rho_t(rho, t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_thermal_conductivity_rho_t_f32</c>.</summary>
    public static float ThermalConductivityRhoT(float rho, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_thermal_conductivity_rho_t_f32(rho, t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_region2_metastable</c>.</summary>
    public static State Region2Metastable(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region2_metastable(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region2_metastable_f32</c>.</summary>
    public static StateF32 Region2Metastable(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region2_metastable_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_dielectric_constant</c>.</summary>
    public static double DielectricConstant(double t, double rho)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_dielectric_constant(t, rho, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_dielectric_constant_f32</c>.</summary>
    public static float DielectricConstant(float t, float rho)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_dielectric_constant_f32(t, rho, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_refractive_index</c>.</summary>
    public static double RefractiveIndex(double t, double rho, double wavelength)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_refractive_index(t, rho, wavelength, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_refractive_index_f32</c>.</summary>
    public static float RefractiveIndex(float t, float rho, float wavelength)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_refractive_index_f32(t, rho, wavelength, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_region_of</c>.</summary>
    public static Region RegionOf(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region_of(p, t, out int output, ref detail), ref detail);
        return ToRegion(output);
    }

    /// <summary>Calls <c>rm_steam_region_of_f32</c>.</summary>
    public static Region RegionOf(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region_of_f32(p, t, out int output, ref detail), ref detail);
        return ToRegion(output);
    }

    /// <summary>Calls <c>rm_steam_saturation_pressure_slope</c>.</summary>
    public static double SaturationPressureSlope(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_pressure_slope(t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_pressure_slope_f32</c>.</summary>
    public static float SaturationPressureSlope(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_pressure_slope_f32(t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_temperature_slope</c>.</summary>
    public static double SaturationTemperatureSlope(double p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_temperature_slope(p, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_saturation_temperature_slope_f32</c>.</summary>
    public static float SaturationTemperatureSlope(float p)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturation_temperature_slope_f32(p, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_vaporization_enthalpy</c>.</summary>
    public static double VaporizationEnthalpy(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_vaporization_enthalpy(t, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_vaporization_enthalpy_f32</c>.</summary>
    public static float VaporizationEnthalpy(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_vaporization_enthalpy_f32(t, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_region3_pt</c>.</summary>
    public static State Region3Pt(double p, double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region3_pt(p, t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region3_pt_f32</c>.</summary>
    public static StateF32 Region3Pt(float p, float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region3_pt_f32(p, t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_liquid_region3</c>.</summary>
    public static State SaturatedLiquidRegion3(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_liquid_region3(t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_liquid_region3_f32</c>.</summary>
    public static StateF32 SaturatedLiquidRegion3(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_liquid_region3_f32(t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_vapor_region3</c>.</summary>
    public static State SaturatedVaporRegion3(double t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_vapor_region3(t, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_saturated_vapor_region3_f32</c>.</summary>
    public static StateF32 SaturatedVaporRegion3(float t)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_saturated_vapor_region3_f32(t, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5_thermal_coefficients</c>.</summary>
    public static double[] Region5ThermalCoefficients(double p, double t)
    {
        Loader.Ensure();
        double[] result = new double[3];
        NativeDetail detail = default;
        int code;
        fixed (double* output = result)
        {
            code = rm_steam_region5_thermal_coefficients(p, t, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }

    /// <summary>Calls <c>rm_steam_region5_thermal_coefficients_f32</c>.</summary>
    public static float[] Region5ThermalCoefficients(float p, float t)
    {
        Loader.Ensure();
        float[] result = new float[3];
        NativeDetail detail = default;
        int code;
        fixed (float* output = result)
        {
            code = rm_steam_region5_thermal_coefficients_f32(p, t, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }

    /// <summary>Calls <c>rm_steam_region5_ph</c>.</summary>
    public static State Region5Ph(double p, double h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5_ph(p, h, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5_ph_f32</c>.</summary>
    public static StateF32 Region5Ph(float p, float h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5_ph_f32(p, h, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5_ps</c>.</summary>
    public static State Region5Ps(double p, double s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5_ps(p, s, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_region5_ps_f32</c>.</summary>
    public static StateF32 Region5Ps(float p, float s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_region5_ps_f32(p, s, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_ph</c>.</summary>
    public static State StatePh(double p, double h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_ph(p, h, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_ph_f32</c>.</summary>
    public static StateF32 StatePh(float p, float h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_ph_f32(p, h, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_ps</c>.</summary>
    public static State StatePs(double p, double s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_ps(p, s, out NativeState output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_state_ps_f32</c>.</summary>
    public static StateF32 StatePs(float p, float s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_state_ps_f32(p, s, out NativeStateF32 output, ref detail), ref detail);
        return output.ToState();
    }

    /// <summary>Calls <c>rm_steam_thermal_coefficients_pt</c>.</summary>
    public static double[] ThermalCoefficientsPt(double p, double t)
    {
        Loader.Ensure();
        double[] result = new double[3];
        NativeDetail detail = default;
        int code;
        fixed (double* output = result)
        {
            code = rm_steam_thermal_coefficients_pt(p, t, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }

    /// <summary>Calls <c>rm_steam_thermal_coefficients_pt_f32</c>.</summary>
    public static float[] ThermalCoefficientsPt(float p, float t)
    {
        Loader.Ensure();
        float[] result = new float[3];
        NativeDetail detail = default;
        int code;
        fixed (float* output = result)
        {
            code = rm_steam_thermal_coefficients_pt_f32(p, t, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }

    /// <summary>Calls <c>rm_steam_quality_ph</c>.</summary>
    public static double QualityPh(double p, double h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_quality_ph(p, h, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_quality_ph_f32</c>.</summary>
    public static float QualityPh(float p, float h)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_quality_ph_f32(p, h, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_quality_ps</c>.</summary>
    public static double QualityPs(double p, double s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_quality_ps(p, s, out double output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_quality_ps_f32</c>.</summary>
    public static float QualityPs(float p, float s)
    {
        Loader.Ensure();
        NativeDetail detail = default;
        Check(rm_steam_quality_ps_f32(p, s, out float output, ref detail), ref detail);
        return output;
    }

    /// <summary>Calls <c>rm_steam_wet_properties_px</c>.</summary>
    public static double[] WetPropertiesPx(double p, double x)
    {
        Loader.Ensure();
        double[] result = new double[4];
        NativeDetail detail = default;
        int code;
        fixed (double* output = result)
        {
            code = rm_steam_wet_properties_px(p, x, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }

    /// <summary>Calls <c>rm_steam_wet_properties_px_f32</c>.</summary>
    public static float[] WetPropertiesPx(float p, float x)
    {
        Loader.Ensure();
        float[] result = new float[4];
        NativeDetail detail = default;
        int code;
        fixed (float* output = result)
        {
            code = rm_steam_wet_properties_px_f32(p, x, output, ref detail);
        }
        Check(code, ref detail);
        return result;
    }
}
