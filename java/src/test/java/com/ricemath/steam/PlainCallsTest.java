package com.ricemath.steam;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/**
 * Plain calls with double and float arguments. The calls below are written with literals and no cast, so
 * the compiler proves that no overload became ambiguous. Each result is compared bit for bit with the
 * result of the plain method found by reflection on the primitive parameter types.
 */
public final class PlainCallsTest {
    private PlainCallsTest() {
    }

    private static int checked;

    private static void bits(Object o, java.util.List<Long> out) throws Exception {
        if (o instanceof Double d) {
            out.add(Double.doubleToRawLongBits(d));
        } else if (o instanceof Float f) {
            out.add((long) Float.floatToRawIntBits(f));
        } else if (o instanceof double[] a) {
            for (double x : a) {
                out.add(Double.doubleToRawLongBits(x));
            }
        } else if (o instanceof float[] a) {
            for (float x : a) {
                out.add((long) Float.floatToRawIntBits(x));
            }
        } else if (o instanceof Record r) {
            for (var rc : r.getClass().getRecordComponents()) {
                bits(rc.getAccessor().invoke(r), out);
            }
        } else {
            throw new AssertionError("unexpected type " + o.getClass());
        }
    }

    private static void same(String name, Object direct, double... args) throws Exception {
        boolean single = direct instanceof Float || direct instanceof float[] || direct instanceof StateF32;
        Class<?> type = single ? float.class : double.class;
        Method found = null;
        for (Method m : Steam.class.getMethods()) {
            if (m.getName().equals(name) && Modifier.isStatic(m.getModifiers()) && m.getParameterCount() == args.length
                    && m.getParameterTypes()[0] == type) {
                found = m;
            }
        }
        Check.require(found != null, "plain method missing: " + name);
        Object[] a = new Object[args.length];
        for (int i = 0; i < a.length; i++) {
            a[i] = single ? (Object) (float) args[i] : (Object) args[i];
        }
        java.util.List<Long> want = new java.util.ArrayList<>();
        java.util.List<Long> got = new java.util.ArrayList<>();
        bits(found.invoke(null, a), want);
        bits(direct, got);
        Check.require(want.equals(got), "bits differ: " + name + (single ? " float" : " double"));
        checked++;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        final double h5 = Steam.region5(1.0, 1500.0).h();
        final double s5 = Steam.region5(1.0, 1500.0).s();
        final float h5f = (float) h5;
        final float s5f = (float) s5;
        // Double arguments.
        same("region1", Steam.region1(3.0, 300.0), 3.0, 300.0);
        same("region2", Steam.region2(1.0, 500.0), 1.0, 500.0);
        same("region3", Steam.region3(500.0, 650.0), 500.0, 650.0);
        same("region5", Steam.region5(1.0, 1500.0), 1.0, 1500.0);
        same("statePt", Steam.statePt(3.0, 300.0), 3.0, 300.0);
        same("region2Metastable", Steam.region2Metastable(1.0, 452.0), 1.0, 452.0);
        same("region3Pt", Steam.region3Pt(50.0, 700.0), 50.0, 700.0);
        same("region5Ph", Steam.region5Ph(1.0, h5), 1.0, h5);
        same("region5Ps", Steam.region5Ps(1.0, s5), 1.0, s5);
        same("statePh", Steam.statePh(3.0, 120.0), 3.0, 120.0);
        same("statePs", Steam.statePs(3.0, 0.4), 3.0, 0.4);
        same("saturatedLiquid", Steam.saturatedLiquid(400.0), 400.0);
        same("saturatedVapor", Steam.saturatedVapor(400.0), 400.0);
        same("saturatedLiquidRegion3", Steam.saturatedLiquidRegion3(640.0), 640.0);
        same("saturatedVaporRegion3", Steam.saturatedVaporRegion3(640.0), 640.0);
        same("thermalCoefficientsPt", Steam.thermalCoefficientsPt(3.0, 300.0), 3.0, 300.0);
        same("region5ThermalCoefficients", Steam.region5ThermalCoefficients(1.0, 1500.0), 1.0, 1500.0);
        same("wetPropertiesPx", Steam.wetPropertiesPx(1.0, 0.5), 1.0, 0.5);
        same("saturationPressure", Steam.saturationPressure(400.0), 400.0);
        same("saturationTemperature", Steam.saturationTemperature(1.0), 1.0);
        same("saturationPressureSlope", Steam.saturationPressureSlope(400.0), 400.0);
        same("saturationTemperatureSlope", Steam.saturationTemperatureSlope(1.0), 1.0);
        same("vaporizationEnthalpy", Steam.vaporizationEnthalpy(400.0), 400.0);
        same("b23Pressure", Steam.b23Pressure(700.0), 700.0);
        same("b23Temperature", Steam.b23Temperature(30.0), 30.0);
        same("surfaceTension", Steam.surfaceTension(300.0), 300.0);
        same("viscosity", Steam.viscosity(997.0, 300.0), 997.0, 300.0);
        same("thermalConductivityBackground", Steam.thermalConductivityBackground(997.0, 300.0), 997.0, 300.0);
        same("thermalConductivity", Steam.thermalConductivity(1.0, 500.0), 1.0, 500.0);
        same("thermalConductivityRhoT", Steam.thermalConductivityRhoT(400.0, 650.0), 400.0, 650.0);
        same("dielectricConstant", Steam.dielectricConstant(300.0, 997.0), 300.0, 997.0);
        same("refractiveIndex", Steam.refractiveIndex(300.0, 997.0, 0.589), 300.0, 997.0, 0.589);
        same("qualityPh", Steam.qualityPh(1.0, 1500.0), 1.0, 1500.0);
        same("qualityPs", Steam.qualityPs(1.0, 4.0), 1.0, 4.0);

        // Float arguments: literals with f, no cast.
        same("region1", Steam.region1(3.0f, 300.0f), 3.0, 300.0);
        same("region2", Steam.region2(1.0f, 500.0f), 1.0, 500.0);
        same("region3", Steam.region3(500.0f, 650.0f), 500.0, 650.0);
        same("region5", Steam.region5(1.0f, 1500.0f), 1.0, 1500.0);
        same("statePt", Steam.statePt(3.0f, 300.0f), 3.0, 300.0);
        same("region2Metastable", Steam.region2Metastable(1.0f, 452.0f), 1.0, 452.0);
        same("region3Pt", Steam.region3Pt(50.0f, 700.0f), 50.0, 700.0);
        same("region5Ph", Steam.region5Ph(1.0f, h5f), 1.0, h5f);
        same("region5Ps", Steam.region5Ps(1.0f, s5f), 1.0, s5f);
        same("statePh", Steam.statePh(3.0f, 120.0f), 3.0, 120.0);
        same("statePs", Steam.statePs(3.0f, 0.5f), 3.0, 0.5);
        same("saturatedLiquid", Steam.saturatedLiquid(400.0f), 400.0);
        same("saturatedVapor", Steam.saturatedVapor(400.0f), 400.0);
        same("saturatedLiquidRegion3", Steam.saturatedLiquidRegion3(640.0f), 640.0);
        same("saturatedVaporRegion3", Steam.saturatedVaporRegion3(640.0f), 640.0);
        same("thermalCoefficientsPt", Steam.thermalCoefficientsPt(3.0f, 300.0f), 3.0, 300.0);
        same("region5ThermalCoefficients", Steam.region5ThermalCoefficients(1.0f, 1500.0f), 1.0, 1500.0);
        same("wetPropertiesPx", Steam.wetPropertiesPx(1.0f, 0.5f), 1.0, 0.5);
        same("saturationPressure", Steam.saturationPressure(400.0f), 400.0);
        same("saturationTemperature", Steam.saturationTemperature(1.0f), 1.0);
        same("saturationPressureSlope", Steam.saturationPressureSlope(400.0f), 400.0);
        same("saturationTemperatureSlope", Steam.saturationTemperatureSlope(1.0f), 1.0);
        same("vaporizationEnthalpy", Steam.vaporizationEnthalpy(400.0f), 400.0);
        same("b23Pressure", Steam.b23Pressure(700.0f), 700.0);
        same("b23Temperature", Steam.b23Temperature(30.0f), 30.0);
        same("surfaceTension", Steam.surfaceTension(300.0f), 300.0);
        same("viscosity", Steam.viscosity(997.0f, 300.0f), 997.0, 300.0);
        same("thermalConductivityBackground", Steam.thermalConductivityBackground(997.0f, 300.0f), 997.0, 300.0);
        same("thermalConductivity", Steam.thermalConductivity(1.0f, 500.0f), 1.0, 500.0);
        same("thermalConductivityRhoT", Steam.thermalConductivityRhoT(400.0f, 650.0f), 400.0, 650.0);
        same("dielectricConstant", Steam.dielectricConstant(300.0f, 997.0f), 300.0, 997.0);
        same("refractiveIndex", Steam.refractiveIndex(300.0f, 997.0f, 0.589f), 300.0, 997.0, 0.589);
        same("qualityPh", Steam.qualityPh(1.0f, 1500.0f), 1.0, 1500.0);
        same("qualityPs", Steam.qualityPs(1.0f, 4.0f), 1.0, 4.0);
        Check.require(checked == 68, "calls checked: " + checked);
        System.out.println("PlainCallsTest ok " + checked);
    }
}
