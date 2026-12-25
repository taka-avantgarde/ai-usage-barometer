import Foundation

// claude-codex.60s.sh --json が唯一のデータ層。認証・バックオフ・設定・Codex 解析は
// すべてあちら側にある。ここで判断を二重に持たない。
struct Usage: Decodable {
    struct Update: Decodable {
        let available: Bool
        let latest: String
    }
    struct Window: Decodable {
        let label: String
        let left: Int
        let color: String
        let resets: String
        let show: Bool
        let pct: Bool
    }
    struct Service: Decodable {
        let name: String
        let on: Bool
        let error: String
        let color: String
        let credits: String
        let windows: [Window]
    }
    let version: String
    let update: Update
    let updated: String
    let services: [Service]
}

enum Plugin {
    static var path: String {
        let fm = FileManager.default
        var candidates: [String] = []
        if let e = ProcessInfo.processInfo.environment["AIBAR_PLUGIN"] { candidates.append(e) }
        if let r = Bundle.main.resourcePath { candidates.append(r + "/claude-codex.60s.sh") }
        let cwd = fm.currentDirectoryPath
        candidates.append(cwd + "/claude-codex.60s.sh")
        candidates.append(cwd + "/../claude-codex.60s.sh")
        for c in candidates where fm.isReadableFile(atPath: c) { return c }
        return candidates[candidates.count - 1]
    }

    @discardableResult
    static func run(_ args: [String]) -> Data? {
        let p = Process()
        let script = path
        p.executableURL = URL(fileURLWithPath: "/bin/bash")
        p.arguments = [script] + args
        var env = ProcessInfo.processInfo.environment
        // ヘルパー解決と更新チェックはこの変数の有無で決まる
        env["SWIFTBAR_PLUGIN_PATH"] = script
        env["AIBAR_NATIVE_APP"] = "1"
        p.environment = env
        let out = Pipe()
        p.standardOutput = out
        p.standardError = FileHandle.nullDevice
        do { try p.run() } catch { return nil }

        var outputData = Data()
        let group = DispatchGroup()
        group.enter()
        DispatchQueue.global().async {
            outputData = out.fileHandleForReading.readDataToEndOfFile()
            group.leave()
        }

        let waitSec: Double = args.contains("--update") ? 60.0 : 15.0
        let timeoutResult = group.wait(timeout: .now() + waitSec)
        if timeoutResult == .timedOut {
            p.terminate()
            return nil
        }
        p.waitUntilExit()
        return outputData
    }

    static func fetch(force: Bool = false) -> Usage? {
        let args = force ? ["--json", "--force"] : ["--json"]
        guard let d = run(args), !d.isEmpty else { return nil }
        return try? JSONDecoder().decode(Usage.self, from: d)
    }

    static func set(_ key: String, _ value: String) {
        run(["--set", key, value])
    }
}

enum Settings {
    static let dir = NSHomeDirectory() + "/.cache/claude-codex-bar"
    private static let lock = NSLock()
    // raw trimmed value cache; "" sentinel means file did not exist or was empty
    private static var cache: [String: String] = [:]

    static func clearMemoryCache() {
        lock.lock()
        cache.removeAll()
        lock.unlock()
    }

    static func read(_ key: String, _ fallback: String, customDir: String? = nil) -> String {
        let useCache = (customDir == nil && key != "auto_updated_version")
        if useCache {
            lock.lock()
            let cached = cache[key]
            lock.unlock()
            if let cached = cached {
                return cached.isEmpty ? fallback : cached
            }
        }
        let targetDir = customDir ?? dir
        let url = URL(fileURLWithPath: targetDir + "/" + key)
        let trimmed: String
        if let s = try? String(contentsOf: url, encoding: .utf8) {
            trimmed = s.trimmingCharacters(in: .whitespacesAndNewlines)
        } else {
            trimmed = ""
        }
        if useCache {
            lock.lock()
            cache[key] = trimmed
            lock.unlock()
        }
        return trimmed.isEmpty ? fallback : trimmed
    }

    static func write(_ key: String, _ value: String, customDir: String? = nil) {
        let useCache = (customDir == nil && key != "auto_updated_version")
        if useCache {
            lock.lock()
            cache[key] = value.trimmingCharacters(in: .whitespacesAndNewlines)
            lock.unlock()
        }
        let targetDir = customDir ?? dir
        let fm = FileManager.default
        if !fm.fileExists(atPath: targetDir) {
            try? fm.createDirectory(atPath: targetDir, withIntermediateDirectories: true,
                                    attributes: [.posixPermissions: 0o700])
        } else {
            try? fm.setAttributes([.posixPermissions: 0o700], ofItemAtPath: targetDir)
        }
        let filePath = targetDir + "/" + key
        try? (value + "\n").write(to: URL(fileURLWithPath: filePath),
                                  atomically: true, encoding: .utf8)
        try? fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: filePath)
    }
}
