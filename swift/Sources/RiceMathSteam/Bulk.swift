import CRiceMathSteam

/// The result of a bulk call: one column for each result, and one code for each row.
public struct BulkResult: Sendable, Equatable {
    /// One array of the rows for each result.
    public let outputs: [[Double]]
    /// One code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value.
    public let status: [Int32]
}

public extension Steam {
    /// The number of functions of the bulk table.
    static func bulkFunctionCount() -> Int {
        Int(rm_steam_function_count())
    }

    /// Run a function of the bulk table over whole columns with one call into the C library.
    /// Each column has the rows, or one value that is used for every row.
    static func bulk(_ name: String, _ columns: [[Double]]) throws -> BulkResult {
        let id = rm_steam_function_id(name)
        guard id >= 0 else {
            throw SteamError(kind: .invalidInput, field: "name", reason: "unknown function", argumentPosition: nil)
        }
        var inputs = 0
        var results = 0
        guard rm_steam_function_shape(id, &inputs, &results) == 0, columns.count == inputs else {
            throw SteamError(kind: .invalidInput, field: "columns", reason: "wrong number of columns", argumentPosition: nil)
        }
        let rows = columns.map(\.count).max() ?? 0
        guard columns.allSatisfy({ $0.count == rows || $0.count == 1 }) else {
            throw SteamError(kind: .invalidInput, field: "columns", reason: "length is not the rows and not 1", argumentPosition: nil)
        }
        let lengths = columns.map(\.count)
        let inputPointers = columns.map { column -> UnsafeMutablePointer<Double> in
            let pointer = UnsafeMutablePointer<Double>.allocate(capacity: max(column.count, 1))
            pointer.initialize(from: column, count: column.count)
            return pointer
        }
        let outputPointers = (0..<results).map { _ in
            let pointer = UnsafeMutablePointer<Double>.allocate(capacity: max(rows, 1))
            pointer.initialize(repeating: 0, count: max(rows, 1))
            return pointer
        }
        defer {
            inputPointers.forEach { $0.deallocate() }
            outputPointers.forEach { $0.deallocate() }
        }
        var status = [Int32](repeating: 0, count: rows)
        let readable: [UnsafePointer<Double>?] = inputPointers.map { UnsafePointer($0) }
        let writable: [UnsafeMutablePointer<Double>?] = outputPointers
        let code = rm_steam_call_batch(id, rows, readable, lengths, writable, &status)
        guard code == 0 else {
            throw SteamError(kind: .invalidInput, field: "columns", reason: "the bulk call failed", argumentPosition: nil)
        }
        let outputs = outputPointers.map { Array(UnsafeBufferPointer(start: $0, count: rows)) }
        return BulkResult(outputs: outputs, status: status)
    }
}
