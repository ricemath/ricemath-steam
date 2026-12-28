import CRiceMathSteam

/// The namespace of all calls of the package.
public enum Steam {}

/// The kind of an error of the C library.
public enum ErrorKind: Sendable, Equatable {
    case invalidInput
    case outOfRange
    case noValue
    case nullPointer
    case panic
    case unknownError
    case invalidStdDev
    case uncertainUnsupported

    init(code: Int32) {
        switch code {
        case 1: self = .invalidInput
        case 2: self = .outOfRange
        case 3: self = .noValue
        case 4: self = .nullPointer
        case 5: self = .panic
        case 7: self = .invalidStdDev
        case 8: self = .uncertainUnsupported
        default: self = .unknownError
        }
    }
}

/// The error that a call throws when the C library refuses the input.
public struct SteamError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the argument, or an empty text when none is named.
    public let field: String
    /// The rule that failed.
    public let reason: String
    /// The zero-based place of the argument, or nil when none is named.
    public let argumentPosition: Int?

    public var description: String {
        "\(kind) \(field): \(reason)"
    }
}

/// The region of water by IF97.
public enum Region: Int32, Sendable {
    case liquid = 1
    case steam = 2
    case denseFluid = 3
    case highTemperatureSteam = 5
}

private func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { bytes in
        String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ status: Int32, _ detail: rm_steam_error_detail) throws {
    if status == 0 {
        return
    }
    let place = Int(status >> 8)
    throw SteamError(
        kind: ErrorKind(code: status & 0xFF),
        field: text(detail.field),
        reason: text(detail.reason),
        argumentPosition: place == 0 ? nil : place - 1
    )
}

func makeRegion(_ code: Int32) throws -> Region {
    guard let value = Region(rawValue: code) else {
        throw SteamError(kind: .unknownError, field: "", reason: "unknown region code", argumentPosition: nil)
    }
    return value
}

func staticText(_ pointer: UnsafePointer<CChar>?) -> String {
    pointer.map { String(cString: $0) } ?? ""
}

public extension Steam {
    /// The version of the C library.
    static func version() -> String {
        staticText(rm_steam_version())
    }
}

/// A number with a standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A `Float` number with a standard deviation.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// The note of a result with a standard deviation. ALWAYS read it.
public struct Note: Sendable, Equatable {
    public enum Kind: Sendable, Equatable {
        case none
        case nearLimit
        case unavailable
        case other
    }

    /// The code of the C library: 0 is nothing to report.
    public let code: Int32
    public var kind: Kind {
        switch code & 0xFF {
        case 0: .none
        case 1: .nearLimit
        case 2: .unavailable
        default: .other
        }
    }
    /// The zero-based input that the note names, or nil.
    public var inputPosition: Int? {
        code >> 8 == 0 ? nil : Int(code >> 8) - 1
    }
    /// The text of the note.
    public var text: String {
        staticText(rm_steam_note_text(code))
    }
}

/// A result with a standard deviation and a note.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = Note(code: c.note)
    }
}

/// A `Float` result with a standard deviation and a note.
public struct MeasuredResultF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note

    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = Note(code: c.note)
    }
}

/// The result of a propagation call: values, standard deviations, notes and the gradient.
public struct Propagation: Sendable, Equatable {
    public let values: [Double]
    public let stdDevs: [Double]
    public let notes: [Note]
    /// The derivative of each output by each input, row-major (output by input).
    public let gradient: [Double]
}

typealias PropagateFunction = @convention(c) (
    UnsafePointer<Double>?, UnsafePointer<Double>?, UnsafePointer<Double>?,
    UnsafeMutablePointer<Double>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<Int32>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<rm_steam_error_detail>?
) -> Int32

struct Propagator: Sendable {
    let inputs: Int
    let outputs: Int
    let call: PropagateFunction
}

func runPropagator(
    _ propagator: Propagator, _ values: [Double], _ stdDevs: [Double], _ correlation: [Double]?
) throws -> Propagation {
    let n = propagator.inputs
    let m = propagator.outputs
    guard values.count == n, stdDevs.count == n, correlation == nil || correlation?.count == n * n else {
        throw SteamError(kind: .invalidInput, field: "values", reason: "wrong number of inputs", argumentPosition: nil)
    }
    var outValues = [Double](repeating: 0, count: m)
    var outStd = [Double](repeating: 0, count: m)
    var outNotes = [Int32](repeating: 0, count: m)
    var grad = [Double](repeating: 0, count: m * n)
    var detail = rm_steam_error_detail()
    let status: Int32
    if let correlation {
        status = propagator.call(values, stdDevs, correlation, &outValues, &outStd, &outNotes, &grad, &detail)
    } else {
        status = propagator.call(values, stdDevs, nil, &outValues, &outStd, &outNotes, &grad, &detail)
    }
    try check(status, detail)
    return Propagation(values: outValues, stdDevs: outStd, notes: outNotes.map { Note(code: $0) }, gradient: grad)
}
