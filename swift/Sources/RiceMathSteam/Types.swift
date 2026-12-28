// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.

import CRiceMathSteam

/// The phase of water.
public enum Phase: Int32, Sendable {
    case liquid = 1
    case vapor = 2
    case supercritical = 3
}

func makePhase(_ code: Int32) throws -> Phase {
    guard let value = Phase(rawValue: code) else {
        throw SteamError(kind: .unknownError, field: "", reason: "unknown phase code",
                         argumentPosition: nil)
    }
    return value
}

/// A state of water with the fields p, t, rho, v, u, h, s, cp, cv, w.
public struct State: Sendable, Equatable {
    public let p: Double
    public let t: Double
    public let rho: Double
    public let v: Double
    public let u: Double
    public let h: Double
    public let s: Double
    public let cp: Double
    public let cv: Double
    public let w: Double

    init(_ c: rm_steam_state) {
        p = c.p
        t = c.t
        rho = c.rho
        v = c.v
        u = c.u
        h = c.h
        s = c.s
        cp = c.cp
        cv = c.cv
        w = c.w
    }

    /// Return a field by its name, or nil for an unknown name.
    public func field(_ name: String) -> Double? {
        switch name {
        case "p": p
        case "t": t
        case "rho": rho
        case "v": v
        case "u": u
        case "h": h
        case "s": s
        case "cp": cp
        case "cv": cv
        case "w": w
        default: nil
        }
    }
}

/// A state of water with the fields p, t, rho, v, u, h, s, cp, cv, w.
public struct StateF32: Sendable, Equatable {
    public let p: Float
    public let t: Float
    public let rho: Float
    public let v: Float
    public let u: Float
    public let h: Float
    public let s: Float
    public let cp: Float
    public let cv: Float
    public let w: Float

    init(_ c: rm_steam_state_f32) {
        p = c.p
        t = c.t
        rho = c.rho
        v = c.v
        u = c.u
        h = c.h
        s = c.s
        cp = c.cp
        cv = c.cv
        w = c.w
    }

    /// Return a field by its name, or nil for an unknown name.
    public func field(_ name: String) -> Float? {
        switch name {
        case "p": p
        case "t": t
        case "rho": rho
        case "v": v
        case "u": u
        case "h": h
        case "s": s
        case "cp": cp
        case "cv": cv
        case "w": w
        default: nil
        }
    }
}

/// A state of water with the fields p, t, rho, v, u, h, s, cp, cv, w.
public struct UncertainState: Sendable, Equatable {
    public let p: MeasuredResult
    public let t: MeasuredResult
    public let rho: MeasuredResult
    public let v: MeasuredResult
    public let u: MeasuredResult
    public let h: MeasuredResult
    public let s: MeasuredResult
    public let cp: MeasuredResult
    public let cv: MeasuredResult
    public let w: MeasuredResult

    init(_ c: rm_steam_state_measured) {
        p = MeasuredResult(c.p)
        t = MeasuredResult(c.t)
        rho = MeasuredResult(c.rho)
        v = MeasuredResult(c.v)
        u = MeasuredResult(c.u)
        h = MeasuredResult(c.h)
        s = MeasuredResult(c.s)
        cp = MeasuredResult(c.cp)
        cv = MeasuredResult(c.cv)
        w = MeasuredResult(c.w)
    }
}

/// A state of water with the fields p, t, rho, v, u, h, s, cp, cv, w.
public struct UncertainStateF32: Sendable, Equatable {
    public let p: MeasuredResultF32
    public let t: MeasuredResultF32
    public let rho: MeasuredResultF32
    public let v: MeasuredResultF32
    public let u: MeasuredResultF32
    public let h: MeasuredResultF32
    public let s: MeasuredResultF32
    public let cp: MeasuredResultF32
    public let cv: MeasuredResultF32
    public let w: MeasuredResultF32

    init(_ c: rm_steam_state_measured_f32) {
        p = MeasuredResultF32(c.p)
        t = MeasuredResultF32(c.t)
        rho = MeasuredResultF32(c.rho)
        v = MeasuredResultF32(c.v)
        u = MeasuredResultF32(c.u)
        h = MeasuredResultF32(c.h)
        s = MeasuredResultF32(c.s)
        cp = MeasuredResultF32(c.cp)
        cv = MeasuredResultF32(c.cv)
        w = MeasuredResultF32(c.w)
    }
}

/// The whole state at a pressure and a temperature (Double form).
public struct WholeState: Sendable, Equatable {
    public let phase: Phase
    public let region: Region
    public let state: State
    public let saturationTemperature: Double?
    public let saturationPressure: Double?
    public let differenceToSaturation: Double?
    public let thermalConductivity: Double?
    public let viscosity: Double

    init(_ c: rm_steam_whole_state) throws {
        phase = try makePhase(c.phase)
        region = try makeRegion(c.region)
        state = State(c.state)
        saturationTemperature = c.has_saturation_temperature == 0 ? nil : c.saturation_temperature
        saturationPressure = c.has_saturation_pressure == 0 ? nil : c.saturation_pressure
        differenceToSaturation = c.has_difference_to_saturation == 0 ? nil : c.difference_to_saturation
        thermalConductivity = c.has_thermal_conductivity == 0 ? nil : c.thermal_conductivity
        viscosity = c.viscosity
    }
}

/// The whole state at a pressure and a temperature (Float form).
public struct WholeStateF32: Sendable, Equatable {
    public let phase: Phase
    public let region: Region
    public let state: StateF32
    public let saturationTemperature: Float?
    public let saturationPressure: Float?
    public let differenceToSaturation: Float?
    public let thermalConductivity: Float?
    public let viscosity: Float

    init(_ c: rm_steam_whole_state_f32) throws {
        phase = try makePhase(c.phase)
        region = try makeRegion(c.region)
        state = StateF32(c.state)
        saturationTemperature = c.has_saturation_temperature == 0 ? nil : c.saturation_temperature
        saturationPressure = c.has_saturation_pressure == 0 ? nil : c.saturation_pressure
        differenceToSaturation = c.has_difference_to_saturation == 0 ? nil : c.difference_to_saturation
        thermalConductivity = c.has_thermal_conductivity == 0 ? nil : c.thermal_conductivity
        viscosity = c.viscosity
    }
}
