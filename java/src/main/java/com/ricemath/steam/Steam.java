package com.ricemath.steam;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentMap;

/**
 * Water and steam properties by the IAPWS-IF97 formulation, through the C library
 * {@code ricemath_steam_capi}.
 *
 * <p>Pressure is in MPa, temperature in K, density in kg/m^3, specific volume in m^3/kg,
 * energies in kJ/kg, entropy and heat capacities in kJ/(kg K), speed of sound in m/s,
 * viscosity in Pa s, thermal conductivity in W/(m K) and surface tension in N/m.
 * Each method uses a confined arena and keeps no memory after the call. The methods are
 * safe to call from many threads at once.
 */
@SuppressWarnings("restricted")
public final class Steam {
    private static final int DETAIL_SIZE = 208;
    private static final int STATE_DOUBLES = 10;
    private static final String LIB_NAME = "ricemath_steam_capi";

    private static final class Native {
        static final Linker LINKER = Linker.nativeLinker();
        static final SymbolLookup LOOKUP = open();
        static final ConcurrentMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    }

    private Steam() {
    }

    /**
     * Returns the file name that this platform gives the C library.
     *
     * @return the expected file name
     */
    public static String libraryFileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return LIB_NAME + ".dll";
        }
        if (os.contains("mac")) {
            return "lib" + LIB_NAME + ".dylib";
        }
        return "lib" + LIB_NAME + ".so";
    }

    private static SymbolLookup open() {
        String file = libraryFileName();
        List<String> tried = new ArrayList<>();
        String prop = System.getProperty("ricemath.steam.lib");
        if (prop != null && !prop.isEmpty()) {
            tried.add("property ricemath.steam.lib=" + prop);
            return named(Path.of(prop), tried);
        }
        String env = System.getenv("RICEMATH_STEAM_LIB");
        if (env != null && !env.isEmpty()) {
            tried.add("environment variable RICEMATH_STEAM_LIB=" + env);
            return named(Path.of(env), tried);
        }
        String key = platformKey(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        String resource = "/native/" + key + "/" + file;
        try (InputStream in = Steam.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-steam");
                Path target = dir.resolve(file);
                dir.toFile().deleteOnExit();
                target.toFile().deleteOnExit();
                Files.copy(in, target);
                return SymbolLookup.libraryLookup(target, Arena.global());
            }
        } catch (IOException e) {
            tried.add("jar resource " + resource + " (" + e.getMessage() + ")");
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError(missingMessage(key, file, tried));
        }
    }

    /**
     * Returns the folder name under {@code native/} for a platform.
     *
     * @param osName the value of the property {@code os.name}
     * @param osArch the value of the property {@code os.arch}
     * @return the name, such as {@code linux-x86_64}
     */
    static String platformKey(String osName, String osArch) {
        String o = osName.toLowerCase(Locale.ROOT);
        String os;
        if (o.contains("win")) {
            os = "windows";
        } else if (o.contains("mac") || o.contains("darwin")) {
            os = "macos";
        } else if (o.contains("linux")) {
            os = "linux";
        } else {
            os = o.replace(' ', '-');
        }
        String a = osArch.toLowerCase(Locale.ROOT);
        String arch = a;
        if (a.equals("amd64") || a.equals("x86_64") || a.equals("x64")) {
            arch = "x86_64";
        } else if (a.equals("aarch64") || a.equals("arm64")) {
            arch = "aarch64";
        }
        return os + "-" + arch;
    }

    /**
     * Builds the error text for a platform whose library is not found.
     *
     * @param key the platform name
     * @param file the library file name
     * @param tried the places that failed
     * @return the message
     */
    static String missingMessage(String key, String file, List<String> tried) {
        return "no C library for the platform " + key + ": the jar holds no native/" + key + "/" + file
                + " and the system path has none; set the system property ricemath.steam.lib or the"
                + " environment variable RICEMATH_STEAM_LIB to the file " + file + " (tried: " + tried + ")";
    }

    private static SymbolLookup named(Path path, List<String> tried) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("cannot load the C library from " + tried
                    + ": the system property ricemath.steam.lib and the environment variable RICEMATH_STEAM_LIB"
                    + " must name the file " + libraryFileName());
        }
    }

    private static MethodHandle handle(String name, Object[] args, boolean withOut) {
        return Native.HANDLES.computeIfAbsent(name, n -> {
            List<MemoryLayout> layouts = new ArrayList<>();
            for (Object a : args) {
                layouts.add(a instanceof Float ? ValueLayout.JAVA_FLOAT : a instanceof Integer ? ValueLayout.JAVA_INT
                        : a instanceof MemorySegment ? ValueLayout.ADDRESS : ValueLayout.JAVA_DOUBLE);
            }
            if (withOut) {
                layouts.add(ValueLayout.ADDRESS);
                layouts.add(ValueLayout.ADDRESS);
            }
            FunctionDescriptor d = FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(new MemoryLayout[0]));
            MemorySegment sym = Native.LOOKUP.find(n).orElseThrow(() -> new UnsatisfiedLinkError("no symbol " + n));
            return Native.LINKER.downcallHandle(sym, d);
        });
    }

    private static int invoke(String name, Arena arena, MemorySegment out, MemorySegment detail, Object[] args) {
        MethodHandle h = handle(name, args, true);
        List<Object> all = new ArrayList<>(List.of(args));
        all.add(out);
        all.add(detail);
        try {
            int status = (int) h.invokeWithArguments(all);
            if (status != 0) {
                throw failure(arena, status, detail);
            }
            return status;
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    private static SteamException failure(Arena arena, int status, MemorySegment d) {
        int kind;
        try {
            MethodHandle h = Native.LINKER.downcallHandle(Native.LOOKUP.find("rm_steam_error_kind").orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
            kind = (int) h.invokeExact(status);
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        int position = (status >> 8) - 1;
        long[] counts = {d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40)};
        String field = d.getString(48);
        String reason = d.getString(80);
        return new SteamException(ErrorKind.of(kind), position, d.get(ValueLayout.JAVA_INT, 4), counts, values, field, reason);
    }

    static MethodHandle bulkHandle(String name, MemoryLayout... layouts) {
        return Native.HANDLES.computeIfAbsent(name, n -> {
            MemorySegment sym = Native.LOOKUP.find(n).orElseThrow(() -> new UnsatisfiedLinkError("no symbol " + n));
            return Native.LINKER.downcallHandle(sym, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        });
    }

    /**
     * Calculates one function for a whole column with one call into the C library.
     *
     * @param name the function name, as in the table of the bulk call
     * @param columns one array for each input, of the rows, or of one value used for every row
     * @return the result columns and one status code for each row
     * @throws IllegalArgumentException for an unknown name, a wrong number of columns, or a length that
     *     is not the rows and not 1
     */
    public static BulkResult bulk(String name, double[]... columns) {
        return Bulk.run(name, columns);
    }

    /**
     * Calculates one function for a whole column with one call into the C library, with statistics.
     * {@link #bulk} does not change. The library calculates the statistics.
     *
     * @param name the function name, as in the table of the bulk call
     * @param options what statistics to ask for
     * @param columns one array for each input, of the rows, or of one value used for every row
     * @return the result columns (none with {@code values} false), the status codes and the statistics
     * @throws IllegalArgumentException for an unknown name, wrong columns or lengths, or bad options
     */
    public static BulkStatsResult bulkStats(String name, BulkStatistics.Options options, double[]... columns) {
        return Bulk.run(name, columns, java.util.Objects.requireNonNull(options));
    }

    /**
     * Returns the number of functions in the C bulk registry.
     *
     * @return the number of valid bulk function ids
     */
    public static int functionCount() {
        return Bulk.functionCount();
    }

    /**
     * Returns the number of calls into the C library that {@link #bulk} has made.
     *
     * @return the count
     */
    public static long bulkCalls() {
        return Bulk.calls();
    }

    static int propagateCall(String name, Arena arena, MemorySegment[] args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        java.util.Arrays.fill(layouts, ValueLayout.ADDRESS);
        MemorySegment sym = Native.LOOKUP.find(name).orElseThrow(() -> new UnsatisfiedLinkError("no symbol " + name));
        MethodHandle h = Native.LINKER.downcallHandle(sym, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try {
            int status = (int) h.invokeWithArguments((Object[]) args);
            if (status != 0) {
                throw failure(arena, status, args[args.length - 1]);
            }
            return status;
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static MemorySegment newDetail(Arena arena) {
        return detail(arena);
    }

    private static MemorySegment detail(Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8);
    }

    private static State state(String name, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8L * STATE_DOUBLES, 8);
            invoke(name, arena, out, detail(arena), args);
            double[] v = out.toArray(ValueLayout.JAVA_DOUBLE);
            return new State(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        }
    }

    private static StateF32 stateF32(String name, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4L * STATE_DOUBLES, 4);
            invoke(name, arena, out, detail(arena), args);
            float[] v = out.toArray(ValueLayout.JAVA_FLOAT);
            return new StateF32(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        }
    }

    private static double scalarF64(String name, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            invoke(name, arena, out, detail(arena), args);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    private static float scalarF32(String name, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            invoke(name, arena, out, detail(arena), args);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    private static Region region(String name, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            invoke(name, arena, out, detail(arena), args);
            return Region.of(out.get(ValueLayout.JAVA_INT, 0));
        }
    }

    private static double[] arrayF64(String name, int n, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8L * n, 8);
            invoke(name, arena, out, detail(arena), args);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    private static float[] arrayF32(String name, int n, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4L * n, 4);
            invoke(name, arena, out, detail(arena), args);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        try {
            MethodHandle h = Native.LINKER.downcallHandle(Native.LOOKUP.find("rm_steam_version").orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment s = (MemorySegment) h.invokeExact();
            return s.reinterpret(256).getString(0);
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /**
     * Calls the C function rm_steam_region1.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region1(double p, double t) {
        return state("rm_steam_region1", p, t);
    }

    /**
     * Calls the C function rm_steam_region1_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region1(float p, float t) {
        return stateF32("rm_steam_region1_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_region2.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region2(double p, double t) {
        return state("rm_steam_region2", p, t);
    }

    /**
     * Calls the C function rm_steam_region2_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region2(float p, float t) {
        return stateF32("rm_steam_region2_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_region3.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region3(double rho, double t) {
        return state("rm_steam_region3", rho, t);
    }

    /**
     * Calls the C function rm_steam_region3_f32.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region3(float rho, float t) {
        return stateF32("rm_steam_region3_f32", rho, t);
    }

    /**
     * Calls the C function rm_steam_region5.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region5(double p, double t) {
        return state("rm_steam_region5", p, t);
    }

    /**
     * Calls the C function rm_steam_region5_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region5(float p, float t) {
        return stateF32("rm_steam_region5_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_state_pt.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State statePt(double p, double t) {
        return state("rm_steam_state_pt", p, t);
    }

    /**
     * Calls the C function rm_steam_state_pt_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 statePt(float p, float t) {
        return stateF32("rm_steam_state_pt_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_saturated_liquid.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State saturatedLiquid(double t) {
        return state("rm_steam_saturated_liquid", t);
    }

    /**
     * Calls the C function rm_steam_saturated_liquid_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 saturatedLiquid(float t) {
        return stateF32("rm_steam_saturated_liquid_f32", t);
    }

    /**
     * Calls the C function rm_steam_saturated_vapor.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State saturatedVapor(double t) {
        return state("rm_steam_saturated_vapor", t);
    }

    /**
     * Calls the C function rm_steam_saturated_vapor_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 saturatedVapor(float t) {
        return stateF32("rm_steam_saturated_vapor_f32", t);
    }

    /**
     * Calls the C function rm_steam_saturation_pressure.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double saturationPressure(double t) {
        return scalarF64("rm_steam_saturation_pressure", t);
    }

    /**
     * Calls the C function rm_steam_saturation_pressure_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float saturationPressure(float t) {
        return scalarF32("rm_steam_saturation_pressure_f32", t);
    }

    /**
     * Calls the C function rm_steam_saturation_temperature.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double saturationTemperature(double p) {
        return scalarF64("rm_steam_saturation_temperature", p);
    }

    /**
     * Calls the C function rm_steam_saturation_temperature_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float saturationTemperature(float p) {
        return scalarF32("rm_steam_saturation_temperature_f32", p);
    }

    /**
     * Calls the C function rm_steam_b23_pressure.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double b23Pressure(double t) {
        return scalarF64("rm_steam_b23_pressure", t);
    }

    /**
     * Calls the C function rm_steam_b23_pressure_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float b23Pressure(float t) {
        return scalarF32("rm_steam_b23_pressure_f32", t);
    }

    /**
     * Calls the C function rm_steam_b23_temperature.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double b23Temperature(double p) {
        return scalarF64("rm_steam_b23_temperature", p);
    }

    /**
     * Calls the C function rm_steam_b23_temperature_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float b23Temperature(float p) {
        return scalarF32("rm_steam_b23_temperature_f32", p);
    }

    /**
     * Calls the C function rm_steam_surface_tension.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double surfaceTension(double t) {
        return scalarF64("rm_steam_surface_tension", t);
    }

    /**
     * Calls the C function rm_steam_surface_tension_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float surfaceTension(float t) {
        return scalarF32("rm_steam_surface_tension_f32", t);
    }

    /**
     * Calls the C function rm_steam_viscosity.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double viscosity(double rho, double t) {
        return scalarF64("rm_steam_viscosity", rho, t);
    }

    /**
     * Calls the C function rm_steam_viscosity_f32.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float viscosity(float rho, float t) {
        return scalarF32("rm_steam_viscosity_f32", rho, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_background.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double thermalConductivityBackground(double rho, double t) {
        return scalarF64("rm_steam_thermal_conductivity_background", rho, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_background_f32.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float thermalConductivityBackground(float rho, float t) {
        return scalarF32("rm_steam_thermal_conductivity_background_f32", rho, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double thermalConductivity(double p, double t) {
        return scalarF64("rm_steam_thermal_conductivity", p, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float thermalConductivity(float p, float t) {
        return scalarF32("rm_steam_thermal_conductivity_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_rho_t.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double thermalConductivityRhoT(double rho, double t) {
        return scalarF64("rm_steam_thermal_conductivity_rho_t", rho, t);
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_rho_t_f32.
     *
     * @param rho input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float thermalConductivityRhoT(float rho, float t) {
        return scalarF32("rm_steam_thermal_conductivity_rho_t_f32", rho, t);
    }

    /**
     * Calls the C function rm_steam_region2_metastable.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region2Metastable(double p, double t) {
        return state("rm_steam_region2_metastable", p, t);
    }

    /**
     * Calls the C function rm_steam_region2_metastable_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region2Metastable(float p, float t) {
        return stateF32("rm_steam_region2_metastable_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_dielectric_constant.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double dielectricConstant(double t, double rho) {
        return scalarF64("rm_steam_dielectric_constant", t, rho);
    }

    /**
     * Calls the C function rm_steam_dielectric_constant_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float dielectricConstant(float t, float rho) {
        return scalarF32("rm_steam_dielectric_constant_f32", t, rho);
    }

    /**
     * Calls the C function rm_steam_refractive_index.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @param wavelength input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double refractiveIndex(double t, double rho, double wavelength) {
        return scalarF64("rm_steam_refractive_index", t, rho, wavelength);
    }

    /**
     * Calls the C function rm_steam_refractive_index_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @param wavelength input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float refractiveIndex(float t, float rho, float wavelength) {
        return scalarF32("rm_steam_refractive_index_f32", t, rho, wavelength);
    }

    /**
     * Calls the C function rm_steam_region_of.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static Region regionOf(double p, double t) {
        return region("rm_steam_region_of", p, t);
    }

    /**
     * Calls the C function rm_steam_region_of_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static Region regionOf(float p, float t) {
        return region("rm_steam_region_of_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_saturation_pressure_slope.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double saturationPressureSlope(double t) {
        return scalarF64("rm_steam_saturation_pressure_slope", t);
    }

    /**
     * Calls the C function rm_steam_saturation_pressure_slope_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float saturationPressureSlope(float t) {
        return scalarF32("rm_steam_saturation_pressure_slope_f32", t);
    }

    /**
     * Calls the C function rm_steam_saturation_temperature_slope.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double saturationTemperatureSlope(double p) {
        return scalarF64("rm_steam_saturation_temperature_slope", p);
    }

    /**
     * Calls the C function rm_steam_saturation_temperature_slope_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float saturationTemperatureSlope(float p) {
        return scalarF32("rm_steam_saturation_temperature_slope_f32", p);
    }

    /**
     * Calls the C function rm_steam_vaporization_enthalpy.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double vaporizationEnthalpy(double t) {
        return scalarF64("rm_steam_vaporization_enthalpy", t);
    }

    /**
     * Calls the C function rm_steam_vaporization_enthalpy_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float vaporizationEnthalpy(float t) {
        return scalarF32("rm_steam_vaporization_enthalpy_f32", t);
    }

    /**
     * Calls the C function rm_steam_region3_pt.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region3Pt(double p, double t) {
        return state("rm_steam_region3_pt", p, t);
    }

    /**
     * Calls the C function rm_steam_region3_pt_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region3Pt(float p, float t) {
        return stateF32("rm_steam_region3_pt_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_saturated_liquid_region3.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State saturatedLiquidRegion3(double t) {
        return state("rm_steam_saturated_liquid_region3", t);
    }

    /**
     * Calls the C function rm_steam_saturated_liquid_region3_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 saturatedLiquidRegion3(float t) {
        return stateF32("rm_steam_saturated_liquid_region3_f32", t);
    }

    /**
     * Calls the C function rm_steam_saturated_vapor_region3.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State saturatedVaporRegion3(double t) {
        return state("rm_steam_saturated_vapor_region3", t);
    }

    /**
     * Calls the C function rm_steam_saturated_vapor_region3_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 saturatedVaporRegion3(float t) {
        return stateF32("rm_steam_saturated_vapor_region3_f32", t);
    }

    /**
     * Calls the C function rm_steam_region5_thermal_coefficients.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double[] region5ThermalCoefficients(double p, double t) {
        return arrayF64("rm_steam_region5_thermal_coefficients", 3, p, t);
    }

    /**
     * Calls the C function rm_steam_region5_thermal_coefficients_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float[] region5ThermalCoefficients(float p, float t) {
        return arrayF32("rm_steam_region5_thermal_coefficients_f32", 3, p, t);
    }

    /**
     * Calls the C function rm_steam_region5_ph.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region5Ph(double p, double h) {
        return state("rm_steam_region5_ph", p, h);
    }

    /**
     * Calls the C function rm_steam_region5_ph_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region5Ph(float p, float h) {
        return stateF32("rm_steam_region5_ph_f32", p, h);
    }

    /**
     * Calls the C function rm_steam_region5_ps.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State region5Ps(double p, double s) {
        return state("rm_steam_region5_ps", p, s);
    }

    /**
     * Calls the C function rm_steam_region5_ps_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 region5Ps(float p, float s) {
        return stateF32("rm_steam_region5_ps_f32", p, s);
    }

    /**
     * Calls the C function rm_steam_state_px.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State statePx(double p, double x) {
        return state("rm_steam_state_px", p, x);
    }

    /**
     * Calls the C function rm_steam_state_px_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 statePx(float p, float x) {
        return stateF32("rm_steam_state_px_f32", p, x);
    }

    /**
     * Calls the C function rm_steam_state_tx.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State stateTx(double t, double x) {
        return state("rm_steam_state_tx", t, x);
    }

    /**
     * Calls the C function rm_steam_state_tx_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 stateTx(float t, float x) {
        return stateF32("rm_steam_state_tx_f32", t, x);
    }

    /**
     * Calls the C function rm_steam_state_tv.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param v input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State stateTv(double t, double v) {
        return state("rm_steam_state_tv", t, v);
    }

    /**
     * Calls the C function rm_steam_state_tv_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param v input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 stateTv(float t, float v) {
        return stateF32("rm_steam_state_tv_f32", t, v);
    }

    /**
     * Calls the C function rm_steam_state_trho.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State stateTrho(double t, double rho) {
        return state("rm_steam_state_trho", t, rho);
    }

    /**
     * Calls the C function rm_steam_state_trho_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 stateTrho(float t, float rho) {
        return stateF32("rm_steam_state_trho_f32", t, rho);
    }

    /**
     * Calls the C function rm_steam_state_pv.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param v input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State statePv(double p, double v) {
        return state("rm_steam_state_pv", p, v);
    }

    /**
     * Calls the C function rm_steam_state_pv_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param v input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 statePv(float p, float v) {
        return stateF32("rm_steam_state_pv_f32", p, v);
    }

    /**
     * Calls the C function rm_steam_state_hs.
     *
     * @param h input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State stateHs(double h, double s) {
        return state("rm_steam_state_hs", h, s);
    }

    /**
     * Calls the C function rm_steam_state_hs_f32.
     *
     * @param h input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 stateHs(float h, float s) {
        return stateF32("rm_steam_state_hs_f32", h, s);
    }

    /**
     * Calls the C function rm_steam_state_ts.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State stateTs(double t, double s) {
        return state("rm_steam_state_ts", t, s);
    }

    /**
     * Calls the C function rm_steam_state_ts_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 stateTs(float t, float s) {
        return stateF32("rm_steam_state_ts_f32", t, s);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double ionizationPkw(double t, double rho) {
        return scalarF64("rm_steam_ionization_pkw", t, rho);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param rho input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float ionizationPkw(float t, float rho) {
        return scalarF32("rm_steam_ionization_pkw_f32", t, rho);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw_pt.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double ionizationPkwPt(double p, double t) {
        return scalarF64("rm_steam_ionization_pkw_pt", p, t);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw_pt_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float ionizationPkwPt(float p, float t) {
        return scalarF32("rm_steam_ionization_pkw_pt_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw_saturated_liquid.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double ionizationPkwSaturatedLiquid(double t) {
        return scalarF64("rm_steam_ionization_pkw_saturated_liquid", t);
    }

    /**
     * Calls the C function rm_steam_ionization_pkw_saturated_liquid_f32.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float ionizationPkwSaturatedLiquid(float t) {
        return scalarF32("rm_steam_ionization_pkw_saturated_liquid_f32", t);
    }

    /**
     * Calls the C function rm_steam_neutral_ph.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double neutralPh(double p, double t) {
        return scalarF64("rm_steam_neutral_ph", p, t);
    }

    /**
     * Calls the C function rm_steam_neutral_ph_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float neutralPh(float p, float t) {
        return scalarF32("rm_steam_neutral_ph_f32", p, t);
    }

    /**
     * Calls the C function rm_steam_pressures_ts; the second value is NaN when there is one root.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double[] pressuresTs(double t, double s) {
        return arrayF64("rm_steam_pressures_ts", 2, t, s);
    }

    /**
     * Calls the C function rm_steam_property with integer codes.
     *
     * @param output input of the function (see java/README.md for the unit)
     * @param input1 input of the function (see java/README.md for the unit)
     * @param value1 input of the function (see java/README.md for the unit)
     * @param input2 input of the function (see java/README.md for the unit)
     * @param value2 input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double property(int output, int input1, double value1, int input2, double value2) {
        return scalarF64("rm_steam_property", output, input1, value1, input2, value2);
    }

    /**
     * Calls the C function rm_steam_property_text with short names.
     *
     * @param output input of the function (see java/README.md for the unit)
     * @param input1 input of the function (see java/README.md for the unit)
     * @param value1 input of the function (see java/README.md for the unit)
     * @param input2 input of the function (see java/README.md for the unit)
     * @param value2 input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double propertyText(String output, String input1, double value1, String input2, double value2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            invoke("rm_steam_property_text", arena, out, detail(arena), new Object[] {arena.allocateFrom(output),
                arena.allocateFrom(input1), value1, arena.allocateFrom(input2), value2});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function rm_steam_pressures_ts_f32; the second value is NaN when there is one root.
     *
     * @param t input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float[] pressuresTs(float t, float s) {
        return arrayF32("rm_steam_pressures_ts_f32", 2, t, s);
    }

    /**
     * Calls the C function rm_steam_property_f32 with integer codes.
     *
     * @param output input of the function (see java/README.md for the unit)
     * @param input1 input of the function (see java/README.md for the unit)
     * @param value1 input of the function (see java/README.md for the unit)
     * @param input2 input of the function (see java/README.md for the unit)
     * @param value2 input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float property(int output, int input1, float value1, int input2, float value2) {
        return scalarF32("rm_steam_property_f32", output, input1, value1, input2, value2);
    }

    /**
     * Calls the C function rm_steam_property_text_f32 with short names.
     *
     * @param output input of the function (see java/README.md for the unit)
     * @param input1 input of the function (see java/README.md for the unit)
     * @param value1 input of the function (see java/README.md for the unit)
     * @param input2 input of the function (see java/README.md for the unit)
     * @param value2 input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float propertyText(String output, String input1, float value1, String input2, float value2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            invoke("rm_steam_property_text_f32", arena, out, detail(arena), new Object[] {arena.allocateFrom(output),
                arena.allocateFrom(input1), value1, arena.allocateFrom(input2), value2});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function rm_steam_state_ph.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State statePh(double p, double h) {
        return state("rm_steam_state_ph", p, h);
    }

    /**
     * Calls the C function rm_steam_state_ph_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 statePh(float p, float h) {
        return stateF32("rm_steam_state_ph_f32", p, h);
    }

    /**
     * Calls the C function rm_steam_state_ps.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static State statePs(double p, double s) {
        return state("rm_steam_state_ps", p, s);
    }

    /**
     * Calls the C function rm_steam_state_ps_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static StateF32 statePs(float p, float s) {
        return stateF32("rm_steam_state_ps_f32", p, s);
    }

    /**
     * Calls the C function rm_steam_thermal_coefficients_pt.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double[] thermalCoefficientsPt(double p, double t) {
        return arrayF64("rm_steam_thermal_coefficients_pt", 3, p, t);
    }

    /**
     * Calls the C function rm_steam_thermal_coefficients_pt_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param t input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float[] thermalCoefficientsPt(float p, float t) {
        return arrayF32("rm_steam_thermal_coefficients_pt_f32", 3, p, t);
    }

    /**
     * Calls the C function rm_steam_quality_ph.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double qualityPh(double p, double h) {
        return scalarF64("rm_steam_quality_ph", p, h);
    }

    /**
     * Calls the C function rm_steam_quality_ph_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param h input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float qualityPh(float p, float h) {
        return scalarF32("rm_steam_quality_ph_f32", p, h);
    }

    /**
     * Calls the C function rm_steam_quality_ps.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double qualityPs(double p, double s) {
        return scalarF64("rm_steam_quality_ps", p, s);
    }

    /**
     * Calls the C function rm_steam_quality_ps_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param s input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float qualityPs(float p, float s) {
        return scalarF32("rm_steam_quality_ps_f32", p, s);
    }

    /**
     * Calls the C function rm_steam_wet_properties_px.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static double[] wetPropertiesPx(double p, double x) {
        return arrayF64("rm_steam_wet_properties_px", 4, p, x);
    }

    /**
     * Calls the C function rm_steam_wet_properties_px_f32.
     *
     * @param p input of the function (see java/README.md for the unit)
     * @param x input of the function (see java/README.md for the unit)
     * @return the result of the function
     * @throws SteamException when the library rejects the input
     */
    public static float[] wetPropertiesPx(float p, float x) {
        return arrayF32("rm_steam_wet_properties_px_f32", 4, p, x);
    }

    private static UncertainResult[] uncertain(String name, int outputs, double[][] corr, String[] names,
            Measured... in) {
        double[] v = new double[in.length];
        double[] u = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            v[i] = in[i].value();
            u[i] = in[i].stdDev();
        }
        return Propagate.call(name, v, u, corr, outputs, names);
    }

    /**
     * Calls the C function rm_steam_region1_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region1(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_region1_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region1_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region1(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region1_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region2_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region2(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_region2_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region2_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region2(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region2_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region3_propagate.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region3(Measured rho, Measured t) {
        return new UncertainState(uncertain("rm_steam_region3_propagate", 10, null, new String[] {"rho", "t"}, rho, t));
    }

    /**
     * Calls the C function rm_steam_region3_propagate with a correlation matrix.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region3(Measured rho, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region3_propagate", 10, corr, new String[] {"rho", "t"}, rho, t));
    }

    /**
     * Calls the C function rm_steam_region5_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_region5_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region5_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region5_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_state_pt_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePt(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_state_pt_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_state_pt_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePt(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_state_pt_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region2_metastable_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region2Metastable(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_region2_metastable_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region2_metastable_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region2Metastable(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region2_metastable_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region3_pt_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region3Pt(Measured p, Measured t) {
        return new UncertainState(uncertain("rm_steam_region3_pt_propagate", 10, null, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region3_pt_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region3Pt(Measured p, Measured t, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region3_pt_propagate", 10, corr, new String[] {"p", "t"}, p, t));
    }

    /**
     * Calls the C function rm_steam_region5_ph_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5Ph(Measured p, Measured h) {
        return new UncertainState(uncertain("rm_steam_region5_ph_propagate", 10, null, new String[] {"p", "h"}, p, h));
    }

    /**
     * Calls the C function rm_steam_region5_ph_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5Ph(Measured p, Measured h, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region5_ph_propagate", 10, corr, new String[] {"p", "h"}, p, h));
    }

    /**
     * Calls the C function rm_steam_region5_ps_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5Ps(Measured p, Measured s) {
        return new UncertainState(uncertain("rm_steam_region5_ps_propagate", 10, null, new String[] {"p", "s"}, p, s));
    }

    /**
     * Calls the C function rm_steam_region5_ps_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState region5Ps(Measured p, Measured s, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_region5_ps_propagate", 10, corr, new String[] {"p", "s"}, p, s));
    }

    /**
     * Calls the C function rm_steam_state_ph_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePh(Measured p, Measured h) {
        return new UncertainState(uncertain("rm_steam_state_ph_propagate", 10, null, new String[] {"p", "h"}, p, h));
    }

    /**
     * Calls the C function rm_steam_state_ph_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePh(Measured p, Measured h, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_state_ph_propagate", 10, corr, new String[] {"p", "h"}, p, h));
    }

    /**
     * Calls the C function rm_steam_state_ps_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePs(Measured p, Measured s) {
        return new UncertainState(uncertain("rm_steam_state_ps_propagate", 10, null, new String[] {"p", "s"}, p, s));
    }

    /**
     * Calls the C function rm_steam_state_ps_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState statePs(Measured p, Measured s, double[][] corr) {
        return new UncertainState(uncertain("rm_steam_state_ps_propagate", 10, corr, new String[] {"p", "s"}, p, s));
    }

    /**
     * Calls the C function rm_steam_saturated_liquid_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState saturatedLiquid(Measured t) {
        return new UncertainState(uncertain("rm_steam_saturated_liquid_propagate", 10, null, new String[] {"t"}, t));
    }

    /**
     * Calls the C function rm_steam_saturated_vapor_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState saturatedVapor(Measured t) {
        return new UncertainState(uncertain("rm_steam_saturated_vapor_propagate", 10, null, new String[] {"t"}, t));
    }

    /**
     * Calls the C function rm_steam_saturated_liquid_region3_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState saturatedLiquidRegion3(Measured t) {
        return new UncertainState(uncertain("rm_steam_saturated_liquid_region3_propagate", 10, null, new String[] {"t"}, t));
    }

    /**
     * Calls the C function rm_steam_saturated_vapor_region3_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainState saturatedVaporRegion3(Measured t) {
        return new UncertainState(uncertain("rm_steam_saturated_vapor_region3_propagate", 10, null, new String[] {"t"}, t));
    }

    /**
     * Calls the C function rm_steam_thermal_coefficients_pt_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] thermalCoefficientsPt(Measured p, Measured t) {
        return uncertain("rm_steam_thermal_coefficients_pt_propagate", 3, null, new String[] {"p", "t"}, p, t);
    }

    /**
     * Calls the C function rm_steam_thermal_coefficients_pt_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] thermalCoefficientsPt(Measured p, Measured t, double[][] corr) {
        return uncertain("rm_steam_thermal_coefficients_pt_propagate", 3, corr, new String[] {"p", "t"}, p, t);
    }

    /**
     * Calls the C function rm_steam_region5_thermal_coefficients_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] region5ThermalCoefficients(Measured p, Measured t) {
        return uncertain("rm_steam_region5_thermal_coefficients_propagate", 3, null, new String[] {"p", "t"}, p, t);
    }

    /**
     * Calls the C function rm_steam_region5_thermal_coefficients_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] region5ThermalCoefficients(Measured p, Measured t, double[][] corr) {
        return uncertain("rm_steam_region5_thermal_coefficients_propagate", 3, corr, new String[] {"p", "t"}, p, t);
    }

    /**
     * Calls the C function rm_steam_wet_properties_px_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param x the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] wetPropertiesPx(Measured p, Measured x) {
        return uncertain("rm_steam_wet_properties_px_propagate", 4, null, new String[] {"p", "x"}, p, x);
    }

    /**
     * Calls the C function rm_steam_wet_properties_px_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param x the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult[] wetPropertiesPx(Measured p, Measured x, double[][] corr) {
        return uncertain("rm_steam_wet_properties_px_propagate", 4, corr, new String[] {"p", "x"}, p, x);
    }

    /**
     * Calls the C function rm_steam_saturation_pressure_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult saturationPressure(Measured t) {
        return uncertain("rm_steam_saturation_pressure_propagate", 1, null, new String[] {"t"}, t)[0];
    }

    /**
     * Calls the C function rm_steam_saturation_temperature_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult saturationTemperature(Measured p) {
        return uncertain("rm_steam_saturation_temperature_propagate", 1, null, new String[] {"p"}, p)[0];
    }

    /**
     * Calls the C function rm_steam_saturation_pressure_slope_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult saturationPressureSlope(Measured t) {
        return uncertain("rm_steam_saturation_pressure_slope_propagate", 1, null, new String[] {"t"}, t)[0];
    }

    /**
     * Calls the C function rm_steam_saturation_temperature_slope_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult saturationTemperatureSlope(Measured p) {
        return uncertain("rm_steam_saturation_temperature_slope_propagate", 1, null, new String[] {"p"}, p)[0];
    }

    /**
     * Calls the C function rm_steam_vaporization_enthalpy_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult vaporizationEnthalpy(Measured t) {
        return uncertain("rm_steam_vaporization_enthalpy_propagate", 1, null, new String[] {"t"}, t)[0];
    }

    /**
     * Calls the C function rm_steam_b23_pressure_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult b23Pressure(Measured t) {
        return uncertain("rm_steam_b23_pressure_propagate", 1, null, new String[] {"t"}, t)[0];
    }

    /**
     * Calls the C function rm_steam_b23_temperature_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult b23Temperature(Measured p) {
        return uncertain("rm_steam_b23_temperature_propagate", 1, null, new String[] {"p"}, p)[0];
    }

    /**
     * Calls the C function rm_steam_surface_tension_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult surfaceTension(Measured t) {
        return uncertain("rm_steam_surface_tension_propagate", 1, null, new String[] {"t"}, t)[0];
    }

    /**
     * Calls the C function rm_steam_viscosity_propagate.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult viscosity(Measured rho, Measured t) {
        return uncertain("rm_steam_viscosity_propagate", 1, null, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_viscosity_propagate with a correlation matrix.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult viscosity(Measured rho, Measured t, double[][] corr) {
        return uncertain("rm_steam_viscosity_propagate", 1, corr, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_background_propagate.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivityBackground(Measured rho, Measured t) {
        return uncertain("rm_steam_thermal_conductivity_background_propagate", 1, null, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_background_propagate with a correlation matrix.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivityBackground(Measured rho, Measured t, double[][] corr) {
        return uncertain("rm_steam_thermal_conductivity_background_propagate", 1, corr, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivity(Measured p, Measured t) {
        return uncertain("rm_steam_thermal_conductivity_propagate", 1, null, new String[] {"p", "t"}, p, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivity(Measured p, Measured t, double[][] corr) {
        return uncertain("rm_steam_thermal_conductivity_propagate", 1, corr, new String[] {"p", "t"}, p, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_rho_t_propagate.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivityRhoT(Measured rho, Measured t) {
        return uncertain("rm_steam_thermal_conductivity_rho_t_propagate", 1, null, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_thermal_conductivity_rho_t_propagate with a correlation matrix.
     *
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param t the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult thermalConductivityRhoT(Measured rho, Measured t, double[][] corr) {
        return uncertain("rm_steam_thermal_conductivity_rho_t_propagate", 1, corr, new String[] {"rho", "t"}, rho, t)[0];
    }

    /**
     * Calls the C function rm_steam_dielectric_constant_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @param rho the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult dielectricConstant(Measured t, Measured rho) {
        return uncertain("rm_steam_dielectric_constant_propagate", 1, null, new String[] {"t", "rho"}, t, rho)[0];
    }

    /**
     * Calls the C function rm_steam_dielectric_constant_propagate with a correlation matrix.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult dielectricConstant(Measured t, Measured rho, double[][] corr) {
        return uncertain("rm_steam_dielectric_constant_propagate", 1, corr, new String[] {"t", "rho"}, t, rho)[0];
    }

    /**
     * Calls the C function rm_steam_refractive_index_propagate.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param wavelength the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult refractiveIndex(Measured t, Measured rho, Measured wavelength) {
        return uncertain("rm_steam_refractive_index_propagate", 1, null, new String[] {"t", "rho", "wavelength"}, t, rho, wavelength)[0];
    }

    /**
     * Calls the C function rm_steam_refractive_index_propagate with a correlation matrix.
     *
     * @param t the input with its std_dev, in the unit of the plain method
     * @param rho the input with its std_dev, in the unit of the plain method
     * @param wavelength the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult refractiveIndex(Measured t, Measured rho, Measured wavelength, double[][] corr) {
        return uncertain("rm_steam_refractive_index_propagate", 1, corr, new String[] {"t", "rho", "wavelength"}, t, rho, wavelength)[0];
    }

    /**
     * Calls the C function rm_steam_quality_ph_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult qualityPh(Measured p, Measured h) {
        return uncertain("rm_steam_quality_ph_propagate", 1, null, new String[] {"p", "h"}, p, h)[0];
    }

    /**
     * Calls the C function rm_steam_quality_ph_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param h the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult qualityPh(Measured p, Measured h, double[][] corr) {
        return uncertain("rm_steam_quality_ph_propagate", 1, corr, new String[] {"p", "h"}, p, h)[0];
    }

    /**
     * Calls the C function rm_steam_quality_ps_propagate.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult qualityPs(Measured p, Measured s) {
        return uncertain("rm_steam_quality_ps_propagate", 1, null, new String[] {"p", "s"}, p, s)[0];
    }

    /**
     * Calls the C function rm_steam_quality_ps_propagate with a correlation matrix.
     *
     * @param p the input with its std_dev, in the unit of the plain method
     * @param s the input with its std_dev, in the unit of the plain method
     * @param corr the correlation matrix of the inputs, n by n
     * @return the result of each output, with its gradient
     * @throws SteamException when the library rejects the input, or no output is available
     */
    public static UncertainResult qualityPs(Measured p, Measured s, double[][] corr) {
        return uncertain("rm_steam_quality_ps_propagate", 1, corr, new String[] {"p", "s"}, p, s)[0];
    }
}
