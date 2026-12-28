import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    static let headers = ["ricemath_steam.h", "ricemath_steam_bulk.h", "ricemath_steam_uncertain.h"]

    func headerNames() throws -> [String] {
        var names: [String] = []
        for header in Self.headers {
            let text = try readRepoText("capi/include/" + header)
            let clean = text.replacingOccurrences(of: "/\\*[\\s\\S]*?\\*/", with: "", options: .regularExpression)
            names += try matches("(?:int32_t|const char \\*)\\s*rm_steam_(\\w+)\\s*\\(", in: clean).map { $0[1] }
        }
        return names
    }

    func wrapperText() throws -> String {
        let folder = try repoRoot().appendingPathComponent("swift/Sources/RiceMathSteam")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.hasSuffix(".swift") }
        var text = ""
        for file in files.sorted() {
            let source = try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
            text += source.split(separator: "\n").filter { !$0.trimmingCharacters(in: .whitespaces).hasPrefix("//") }
                .joined(separator: "\n")
        }
        return text
    }

    func excuses() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try readRepoText("swift/not-in-this-package.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason: \(line)")
            if parts.count == 2 {
                result[parts[0]] = parts[1]
            }
        }
        return result
    }

    func testEveryFunctionOfTheHeadersHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the coverage test found no function in the C headers")
        let wrapper = try wrapperText()
        let reasons = try excuses()
        var missing: [String] = []
        for name in names {
            let wrapped = wrapper.range(of: "\\brm_steam_\(name)\\b", options: .regularExpression) != nil
            if !wrapped && reasons[name] == nil {
                missing.append(name)
            }
            if wrapped && reasons[name] != nil {
                XCTFail("\(name) has a call in the wrapper and a line in not-in-this-package.tsv")
            }
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in swift/not-in-this-package.tsv for: \(missing.joined(separator: ", "))")
        for name in reasons.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which no header declares")
        }
    }

    func testReasonsAreNotEmpty() throws {
        for (name, reason) in try excuses() {
            XCTAssertFalse(reason.trimmingCharacters(in: .whitespaces).isEmpty, "\(name) has no reason")
        }
    }
}
