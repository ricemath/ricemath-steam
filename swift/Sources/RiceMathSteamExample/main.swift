import Foundation
import RiceMathSteam

do {
    let state = try Steam.region1(3.0, 300.0)
    print(String(format: "rho = %.6f kg/m3, h = %.6f kJ/kg", state.rho, state.h))
    let measured = try Steam.region1(Measured(3.0, stdDev: 0.05), Measured(300.0, stdDev: 2.0))
    print(String(format: "h = %.4f kJ/kg, std dev = %.4f, note = %@", measured.h.value, measured.h.stdDev, measured.h.note.text))
    _ = try Steam.region1(-1.0, 300.0)
} catch let error as SteamError {
    print("\(error.kind) \(error.field): \(error.reason)")
}
