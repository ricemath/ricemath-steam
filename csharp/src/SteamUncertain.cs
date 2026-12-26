namespace RiceMath.Steam;

// Uncertain overloads: the same name as the plain method, with each real argument a Measured.
// Each XPropagate method is the lower level: spans of values and standard deviations, and an
// optional row-major correlation matrix (empty means identity). They call rm_steam_<name>_propagate.
public static partial class Steam
{
    private static readonly string[] P = ["p"];
    private static readonly string[] T = ["t"];
    private static readonly string[] PT = ["p", "t"];
    private static readonly string[] RhoT = ["rho", "t"];
    private static readonly string[] TRho = ["t", "rho"];
    private static readonly string[] PH = ["p", "h"];
    private static readonly string[] PS = ["p", "s"];
    private static readonly string[] PX = ["p", "x"];

    private static MeasuredResult One(
        string entry, string[] names, ReadOnlySpan<double> v, ReadOnlySpan<double> s, ReadOnlySpan<double> c) =>
        UncertainCore.Run(entry, names, 1, v, s, c)[0];

    /// <summary>Uncertain form of <see cref="Region1(double, double)"/>.</summary>
    public static StateMeasured Region1(Measured p, Measured t) => Region1Propagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region1</c>.</summary>
    public static StateMeasured Region1Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region1", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region2(double, double)"/>.</summary>
    public static StateMeasured Region2(Measured p, Measured t) => Region2Propagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region2</c>.</summary>
    public static StateMeasured Region2Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region2", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region3(double, double)"/>.</summary>
    public static StateMeasured Region3(Measured rho, Measured t) => Region3Propagate([rho.Value, t.Value], [rho.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region3</c>.</summary>
    public static StateMeasured Region3Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region3", RhoT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region5(double, double)"/>.</summary>
    public static StateMeasured Region5(Measured p, Measured t) => Region5Propagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region5</c>.</summary>
    public static StateMeasured Region5Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region5", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="StatePt(double, double)"/>.</summary>
    public static StateMeasured StatePt(Measured p, Measured t) => StatePtPropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>StatePt</c>.</summary>
    public static StateMeasured StatePtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("state_pt", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturatedLiquid(double)"/>.</summary>
    public static StateMeasured SaturatedLiquid(Measured t) => SaturatedLiquidPropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturatedLiquid</c>.</summary>
    public static StateMeasured SaturatedLiquidPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("saturated_liquid", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturatedVapor(double)"/>.</summary>
    public static StateMeasured SaturatedVapor(Measured t) => SaturatedVaporPropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturatedVapor</c>.</summary>
    public static StateMeasured SaturatedVaporPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("saturated_vapor", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region2Metastable(double, double)"/>.</summary>
    public static StateMeasured Region2Metastable(Measured p, Measured t) => Region2MetastablePropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region2Metastable</c>.</summary>
    public static StateMeasured Region2MetastablePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region2_metastable", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region3Pt(double, double)"/>.</summary>
    public static StateMeasured Region3Pt(Measured p, Measured t) => Region3PtPropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region3Pt</c>.</summary>
    public static StateMeasured Region3PtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region3_pt", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturatedLiquidRegion3(double)"/>.</summary>
    public static StateMeasured SaturatedLiquidRegion3(Measured t) => SaturatedLiquidRegion3Propagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturatedLiquidRegion3</c>.</summary>
    public static StateMeasured SaturatedLiquidRegion3Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("saturated_liquid_region3", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturatedVaporRegion3(double)"/>.</summary>
    public static StateMeasured SaturatedVaporRegion3(Measured t) => SaturatedVaporRegion3Propagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturatedVaporRegion3</c>.</summary>
    public static StateMeasured SaturatedVaporRegion3Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("saturated_vapor_region3", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region5Ph(double, double)"/>.</summary>
    public static StateMeasured Region5Ph(Measured p, Measured h) => Region5PhPropagate([p.Value, h.Value], [p.StdDev, h.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region5Ph</c>.</summary>
    public static StateMeasured Region5PhPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region5_ph", PH, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region5Ps(double, double)"/>.</summary>
    public static StateMeasured Region5Ps(Measured p, Measured s) => Region5PsPropagate([p.Value, s.Value], [p.StdDev, s.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region5Ps</c>.</summary>
    public static StateMeasured Region5PsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("region5_ps", PS, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="StatePh(double, double)"/>.</summary>
    public static StateMeasured StatePh(Measured p, Measured h) => StatePhPropagate([p.Value, h.Value], [p.StdDev, h.StdDev], default);

    /// <summary>Spans and correlation form of <c>StatePh</c>.</summary>
    public static StateMeasured StatePhPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("state_ph", PH, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="StatePs(double, double)"/>.</summary>
    public static StateMeasured StatePs(Measured p, Measured s) => StatePsPropagate([p.Value, s.Value], [p.StdDev, s.StdDev], default);

    /// <summary>Spans and correlation form of <c>StatePs</c>.</summary>
    public static StateMeasured StatePsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.State("state_ps", PS, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturationPressure(double)"/>.</summary>
    public static MeasuredResult SaturationPressure(Measured t) => SaturationPressurePropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturationPressure</c>.</summary>
    public static MeasuredResult SaturationPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("saturation_pressure", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturationTemperature(double)"/>.</summary>
    public static MeasuredResult SaturationTemperature(Measured p) => SaturationTemperaturePropagate([p.Value], [p.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturationTemperature</c>.</summary>
    public static MeasuredResult SaturationTemperaturePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("saturation_temperature", P, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="B23Pressure(double)"/>.</summary>
    public static MeasuredResult B23Pressure(Measured t) => B23PressurePropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>B23Pressure</c>.</summary>
    public static MeasuredResult B23PressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("b23_pressure", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="B23Temperature(double)"/>.</summary>
    public static MeasuredResult B23Temperature(Measured p) => B23TemperaturePropagate([p.Value], [p.StdDev], default);

    /// <summary>Spans and correlation form of <c>B23Temperature</c>.</summary>
    public static MeasuredResult B23TemperaturePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("b23_temperature", P, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SurfaceTension(double)"/>.</summary>
    public static MeasuredResult SurfaceTension(Measured t) => SurfaceTensionPropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SurfaceTension</c>.</summary>
    public static MeasuredResult SurfaceTensionPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("surface_tension", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Viscosity(double, double)"/>.</summary>
    public static MeasuredResult Viscosity(Measured rho, Measured t) => ViscosityPropagate([rho.Value, t.Value], [rho.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Viscosity</c>.</summary>
    public static MeasuredResult ViscosityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("viscosity", RhoT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="ThermalConductivityBackground(double, double)"/>.</summary>
    public static MeasuredResult ThermalConductivityBackground(Measured rho, Measured t) => ThermalConductivityBackgroundPropagate([rho.Value, t.Value], [rho.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>ThermalConductivityBackground</c>.</summary>
    public static MeasuredResult ThermalConductivityBackgroundPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("thermal_conductivity_background", RhoT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="ThermalConductivity(double, double)"/>.</summary>
    public static MeasuredResult ThermalConductivity(Measured p, Measured t) => ThermalConductivityPropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>ThermalConductivity</c>.</summary>
    public static MeasuredResult ThermalConductivityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("thermal_conductivity", PT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="ThermalConductivityRhoT(double, double)"/>.</summary>
    public static MeasuredResult ThermalConductivityRhoT(Measured rho, Measured t) => ThermalConductivityRhoTPropagate([rho.Value, t.Value], [rho.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>ThermalConductivityRhoT</c>.</summary>
    public static MeasuredResult ThermalConductivityRhoTPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("thermal_conductivity_rho_t", RhoT, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="DielectricConstant(double, double)"/>.</summary>
    public static MeasuredResult DielectricConstant(Measured t, Measured rho) => DielectricConstantPropagate([t.Value, rho.Value], [t.StdDev, rho.StdDev], default);

    /// <summary>Spans and correlation form of <c>DielectricConstant</c>.</summary>
    public static MeasuredResult DielectricConstantPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("dielectric_constant", TRho, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="RefractiveIndex(double, double, double)"/>.</summary>
    public static MeasuredResult RefractiveIndex(Measured t, Measured rho, Measured wavelength) => RefractiveIndexPropagate([t.Value, rho.Value, wavelength.Value], [t.StdDev, rho.StdDev, wavelength.StdDev], default);

    /// <summary>Spans and correlation form of <c>RefractiveIndex</c>.</summary>
    public static MeasuredResult RefractiveIndexPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("refractive_index", ["t", "rho", "wavelength"], value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturationPressureSlope(double)"/>.</summary>
    public static MeasuredResult SaturationPressureSlope(Measured t) => SaturationPressureSlopePropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturationPressureSlope</c>.</summary>
    public static MeasuredResult SaturationPressureSlopePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("saturation_pressure_slope", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="SaturationTemperatureSlope(double)"/>.</summary>
    public static MeasuredResult SaturationTemperatureSlope(Measured p) => SaturationTemperatureSlopePropagate([p.Value], [p.StdDev], default);

    /// <summary>Spans and correlation form of <c>SaturationTemperatureSlope</c>.</summary>
    public static MeasuredResult SaturationTemperatureSlopePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("saturation_temperature_slope", P, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="VaporizationEnthalpy(double)"/>.</summary>
    public static MeasuredResult VaporizationEnthalpy(Measured t) => VaporizationEnthalpyPropagate([t.Value], [t.StdDev], default);

    /// <summary>Spans and correlation form of <c>VaporizationEnthalpy</c>.</summary>
    public static MeasuredResult VaporizationEnthalpyPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("vaporization_enthalpy", T, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="QualityPh(double, double)"/>.</summary>
    public static MeasuredResult QualityPh(Measured p, Measured h) => QualityPhPropagate([p.Value, h.Value], [p.StdDev, h.StdDev], default);

    /// <summary>Spans and correlation form of <c>QualityPh</c>.</summary>
    public static MeasuredResult QualityPhPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("quality_ph", PH, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="QualityPs(double, double)"/>.</summary>
    public static MeasuredResult QualityPs(Measured p, Measured s) => QualityPsPropagate([p.Value, s.Value], [p.StdDev, s.StdDev], default);

    /// <summary>Spans and correlation form of <c>QualityPs</c>.</summary>
    public static MeasuredResult QualityPsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => One("quality_ps", PS, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="Region5ThermalCoefficients(double, double)"/>: three outputs.</summary>
    public static MeasuredResult[] Region5ThermalCoefficients(Measured p, Measured t) => Region5ThermalCoefficientsPropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>Region5ThermalCoefficients</c>.</summary>
    public static MeasuredResult[] Region5ThermalCoefficientsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.Run("region5_thermal_coefficients", PT, 3, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="ThermalCoefficientsPt(double, double)"/>: three outputs.</summary>
    public static MeasuredResult[] ThermalCoefficientsPt(Measured p, Measured t) => ThermalCoefficientsPtPropagate([p.Value, t.Value], [p.StdDev, t.StdDev], default);

    /// <summary>Spans and correlation form of <c>ThermalCoefficientsPt</c>.</summary>
    public static MeasuredResult[] ThermalCoefficientsPtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.Run("thermal_coefficients_pt", PT, 3, value, stdDev, correlation);

    /// <summary>Uncertain form of <see cref="WetPropertiesPx(double, double)"/>: four outputs.</summary>
    public static MeasuredResult[] WetPropertiesPx(Measured p, Measured x) => WetPropertiesPxPropagate([p.Value, x.Value], [p.StdDev, x.StdDev], default);

    /// <summary>Spans and correlation form of <c>WetPropertiesPx</c>.</summary>
    public static MeasuredResult[] WetPropertiesPxPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) => UncertainCore.Run("wet_properties_px", PX, 4, value, stdDev, correlation);
}
