import Foundation

/// A fault of the test set-up: a missing file, variable or symbol is a failure, never a skip.
struct SetupFault: Error, CustomStringConvertible {
    let description: String
}

/// The root of the repository: the nearest parent folder that has `capi/include`.
func repoRoot(_ file: String = #filePath) throws -> URL {
    var url = URL(fileURLWithPath: file).deletingLastPathComponent()
    while !FileManager.default.fileExists(atPath: url.appendingPathComponent("capi/include").path) {
        let parent = url.deletingLastPathComponent()
        if parent.path == url.path {
            throw SetupFault(description: "no repository root above \(file)")
        }
        url = parent
    }
    return url
}

func readRepoText(_ path: String) throws -> String {
    try String(contentsOf: try repoRoot().appendingPathComponent(path), encoding: .utf8)
}

func number(_ text: String) throws -> Double {
    switch text {
    case "nan": return .nan
    case "inf": return .infinity
    case "-inf": return -.infinity
    default:
        guard let value = Double(text) else {
            throw SetupFault(description: "not a number: \(text)")
        }
        return value
    }
}

func matches(_ pattern: String, in text: String) throws -> [[String]] {
    let regex = try NSRegularExpression(pattern: pattern)
    let range = NSRange(text.startIndex..., in: text)
    return regex.matches(in: text, range: range).map { match in
        (0..<match.numberOfRanges).map { index in
            Range(match.range(at: index), in: text).map { String(text[$0]) } ?? ""
        }
    }
}
