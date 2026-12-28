import Foundation
import RiceMathSteam
import XCTest

final class ReplayTests: XCTestCase {
    static func pick(_ state: State, _ field: String?) throws -> Double {
        guard let field, let value = state.field(field) else {
            throw SetupFault(description: "no field \(field ?? "nil") in State")
        }
        return value
    }

    static func pick(_ state: StateF32, _ field: String?) throws -> Double {
        guard let field, let value = state.field(field) else {
            throw SetupFault(description: "no field \(field ?? "nil") in StateF32")
        }
        return Double(value)
    }

    static func evaluate(_ name: String, _ field: String?, _ a: [Double]) throws -> Double {
        switch name {
        case "region1": return try pick(Steam.region1(a[0], a[1]), field)
        case "region2": return try pick(Steam.region2(a[0], a[1]), field)
        case "region3": return try pick(Steam.region3(a[0], a[1]), field)
        case "region5": return try pick(Steam.region5(a[0], a[1]), field)
        case "state_pt": return try pick(Steam.statePt(a[0], a[1]), field)
        case "saturated_liquid": return try pick(Steam.saturatedLiquid(a[0]), field)
        case "saturated_vapor": return try pick(Steam.saturatedVapor(a[0]), field)
        case "saturation_pressure": return try Steam.saturationPressure(a[0])
        case "saturation_temperature": return try Steam.saturationTemperature(a[0])
        case "b23_pressure": return try Steam.b23Pressure(a[0])
        case "b23_temperature": return try Steam.b23Temperature(a[0])
        case "surface_tension": return try Steam.surfaceTension(a[0])
        case "viscosity": return try Steam.viscosity(a[0], a[1])
        case "thermal_conductivity_background": return try Steam.thermalConductivityBackground(a[0], a[1])
        case "region_of": return Double(try Steam.regionOf(a[0], a[1]).rawValue)
        default: throw SetupFault(description: "no replay call for \(name)")
        }
    }

    static func evaluate32(_ name: String, _ field: String?, _ a: [Double]) throws -> Double {
        let f = a.map { Float($0) }
        switch name {
        case "region1": return try pick(Steam.region1(f[0], f[1]), field)
        case "region2": return try pick(Steam.region2(f[0], f[1]), field)
        case "region3": return try pick(Steam.region3(f[0], f[1]), field)
        case "region5": return try pick(Steam.region5(f[0], f[1]), field)
        case "state_pt": return try pick(Steam.statePt(f[0], f[1]), field)
        case "saturated_liquid": return try pick(Steam.saturatedLiquid(f[0]), field)
        case "saturated_vapor": return try pick(Steam.saturatedVapor(f[0]), field)
        case "saturation_pressure": return Double(try Steam.saturationPressure(f[0]))
        case "saturation_temperature": return Double(try Steam.saturationTemperature(f[0]))
        case "b23_pressure": return Double(try Steam.b23Pressure(f[0]))
        case "b23_temperature": return Double(try Steam.b23Temperature(f[0]))
        case "surface_tension": return Double(try Steam.surfaceTension(f[0]))
        case "viscosity": return Double(try Steam.viscosity(f[0], f[1]))
        case "thermal_conductivity_background": return Double(try Steam.thermalConductivityBackground(f[0], f[1]))
        case "region_of": return Double(try Steam.regionOf(f[0], f[1]).rawValue)
        default: throw SetupFault(description: "no replay call for \(name)")
        }
    }

    static func kind(_ name: String) throws -> ErrorKind {
        switch name {
        case "InvalidInput": return .invalidInput
        case "OutOfRange": return .outOfRange
        case "NoValue": return .noValue
        default: throw SetupFault(description: "unknown error kind \(name)")
        }
    }

    /// Replay one fixture file: route O (the oracle), route T (the verification value) and route P.
    func replay(_ file: String, single: Bool) throws -> (rows: Int, errors: Int, names: Set<String>) {
        var failures: [String] = []
        var last: [String: (Double, Double)] = [:]
        var names = Set<String>()
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var rows = 0
        var errors = 0
        for line in try readRepoText("tests/fixtures/" + file).split(separator: "\n", omittingEmptySubsequences: false) {
            if line.isEmpty || line.hasPrefix("#") || line.hasPrefix("function\t") {
                continue
            }
            let r = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let key = r[0].split(separator: ".", maxSplits: 1).map(String.init)
            let args = try (r[2] == "-" ? [r[1]] : [r[1], r[2]]).map(number)
            names.insert(key[0])
            let at = "\(file) \(r[0]) \(args)"
            rows += 1
            var got: Double?
            var failure: SteamError?
            do {
                got = single ? try Self.evaluate32(key[0], key.count > 1 ? key[1] : nil, args)
                             : try Self.evaluate(key[0], key.count > 1 ? key[1] : nil, args)
            } catch let error as SteamError {
                failure = error
            }
            if r[3] != "-" {
                errors += 1
                let want = r[3].split(separator: ":", maxSplits: 1).map(String.init)
                let expected = try Self.kind(want[0])
                if failure == nil || failure?.kind != expected || (want.count > 1 && want[1] != failure?.field) {
                    failures.append("\(at): expected \(r[3]), got \(failure.map { "\($0)" } ?? "no error")")
                }
                continue
            }
            guard let y = got else {
                failures.append("\(at): unexpected \(failure.map { "\($0)" } ?? "no value")")
                continue
            }
            let oracle = try number(r[4])
            let bound = try number(r[6]) * eps * number(r[5])
            if !(abs(y - oracle) <= bound) {
                failures.append("\(at): route O: got \(y) oracle \(oracle) bound \(bound)")
            }
            if r[7] != "-" && r[8] != "-", !(abs(y - (try number(r[7]))) <= bound + (try number(r[8]))) {
                failures.append("\(at): route T")
            }
            if r[9] != "-" {
                let previous = last.updateValue((y, bound), forKey: r[10])
                let before = previous?.0 ?? y
                let step = r[9] == "up" ? y - before : before - y
                if let previous, -step > 2 * max(bound, previous.1) {
                    failures.append("\(at): route P")
                }
            }
        }
        XCTAssertTrue(rows > 5000 && errors > 100, "too few rows: \(rows) \(errors)")
        XCTAssertTrue(failures.isEmpty, "\(failures.count) failed rows in \(file):\n" + failures.prefix(20).joined(separator: "\n"))
        return (rows, errors, names)
    }

    func testReplayDouble() throws {
        let result = try replay("values.tsv", single: false)
        print("replay double: \(result.rows) rows, \(result.errors) error rows")
    }

    func testReplayFloat() throws {
        let result = try replay("values_f32.tsv", single: true)
        print("replay float: \(result.rows) rows, \(result.errors) error rows")
    }

    /// A function with no replay data is named with the reason. It is not a failure.
    func testNamesFunctionsWithoutReplayData() throws {
        let plain = try replay("values.tsv", single: false).names
        let uncertain = try readRepoText("tests/data/uncertain_reference.tsv").split(separator: "\n")
            .filter { !$0.hasPrefix("#") }.map { String($0.split(separator: "\t")[0]) }
        let covered = plain.union(uncertain.map { $0 == "conductivity_background" ? "thermal_conductivity_background" : $0 })
        let headers = try readRepoText("capi/include/ricemath_steam.h")
        let all = try matches("rm_steam_(\\w+)\\(double[^;]*detail\\);", in: headers).map { $0[1] }
        XCTAssertFalse(all.isEmpty)
        for name in all where !covered.contains(name) {
            print("NO REPLAY DATA: \(name): no row in tests/fixtures/values.tsv or tests/data/uncertain_reference.tsv")
        }
    }

    func near(_ a: Double, _ b: Double, _ scale: Double) -> Bool {
        abs(a - b) <= 1e-9 * max(abs(a), abs(b)) + 1e-14 * (1.0 + abs(scale))
    }

    /// Replay tests/data/uncertain_reference.tsv through the propagation call, with exact inputs.
    func testUncertainReference() throws {
        var rows = 0
        for line in try readRepoText("tests/data/uncertain_reference.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let c = line.split(separator: "\t").map(String.init)
            let xs = try c[1].split(separator: ",").map { try number(String($0)) }
            let name = c[0] == "conductivity_background" ? "thermal_conductivity_background" : c[0]
            let result = try Steam.propagate(name, values: xs, stdDevs: xs.map { _ in 0 })
            let index = try XCTUnwrap(Int(c[2]))
            let value = result.values[index]
            XCTAssertTrue(near(value, try number(c[3]), 0), "\(line): value \(value)")
            let n = xs.count
            XCTAssertEqual(c.count - 4, n, "\(line): gradient length")
            for i in 0..<n {
                let got = result.gradient[index * n + i]
                XCTAssertTrue(near(got, try number(c[4 + i]), value), "\(line): gradient \(got)")
            }
            XCTAssertEqual(result.stdDevs[index], 0, "\(line): stdDev of exact inputs")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 250)
    }
}
