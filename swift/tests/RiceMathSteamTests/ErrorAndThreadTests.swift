import Foundation
import RiceMathSteam
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheArgument() {
        XCTAssertThrowsError(try Steam.region1(-1.0, 300.0)) { error in
            guard let e = error as? SteamError else { return XCTFail("not a SteamError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "p")
            XCTAssertEqual(e.argumentPosition, 0)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testSecondArgumentPosition() {
        XCTAssertThrowsError(try Steam.region1(Float(3), Float.nan)) { error in
            let e = error as? SteamError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "t")
            XCTAssertEqual(e?.argumentPosition, 1)
        }
    }

    func testOutOfRange() {
        XCTAssertThrowsError(try Steam.region1(3.0, 900.0)) { error in
            XCTAssertEqual((error as? SteamError)?.kind, .outOfRange)
        }
    }

    func testBadStdDev() {
        XCTAssertThrowsError(try Steam.region1(Measured(3.0, stdDev: -1.0), Measured(300.0))) { error in
            XCTAssertEqual((error as? SteamError)?.kind, .invalidStdDev)
        }
    }

    func testNoErrorGivesAResult() throws {
        let state = try Steam.region1(3.0, 300.0)
        XCTAssertEqual(state.rho, 1 / state.v, accuracy: 1e-9)
        XCTAssertFalse(Steam.version().isEmpty)
    }

    func testResultWithStdDevAndNote() throws {
        let exact = try Steam.statePt(Measured(10.0), Measured(500.0))
        XCTAssertEqual(exact.h.stdDev, 0)
        XCTAssertEqual(exact.h.note.kind, .none)
        let measured = try Steam.statePt(Measured(10.0, stdDev: 0.1), Measured(500.0, stdDev: 1.0))
        XCTAssertGreaterThan(measured.h.stdDev, 0)
        XCTAssertEqual(measured.h.value, exact.h.value)
        let near = try Steam.region1(Measured(3.0, stdDev: 0.01), Measured(273.16, stdDev: 0.01))
        XCTAssertEqual(near.h.note.kind, .nearLimit)
        XCTAssertFalse(near.h.note.text.isEmpty)
    }

    func testBulkMatchesSingleCalls() throws {
        let temperatures = [300.0, 350.0, 400.0]
        let result = try Steam.bulk("saturation_pressure", [temperatures])
        XCTAssertEqual(result.status, [0, 0, 0])
        for (row, t) in temperatures.enumerated() {
            XCTAssertEqual(result.outputs[0][row], try Steam.saturationPressure(t))
        }
        XCTAssertThrowsError(try Steam.bulk("no_such_function", [temperatures]))
    }

    func testWholeStateAndTextProperty() throws {
        let whole = try Steam.steamState(3.0, 300.0)
        XCTAssertEqual(whole.region, .liquid)
        XCTAssertEqual(whole.phase, .liquid)
        let h = try Steam.propertyText("enthalpy", "pressure", 3.0, "temperature", 300.0)
        XCTAssertEqual(h, try Steam.region1(3.0, 300.0).h, accuracy: 1e-9)
    }
}

final class Box: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Double] = []

    func add(_ value: Double) {
        lock.lock()
        values.append(value)
        lock.unlock()
    }

    var all: [Double] {
        lock.lock()
        defer { lock.unlock() }
        return values
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResults() throws {
        let expected = try (0..<50).map { try Steam.statePt(1.0 + Double($0) * 0.1, 500.0).h }
        let box = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for round in 0..<50 {
                if let state = try? Steam.statePt(1.0 + Double(round) * 0.1, 500.0) {
                    box.add(state.h)
                }
            }
        }
        let got = box.all.sorted()
        XCTAssertEqual(got, Array(repeating: expected, count: 4).flatMap { $0 }.sorted())
    }
}
