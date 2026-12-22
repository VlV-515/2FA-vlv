// The Swift half of the comparison. Compiled together with the sources in `legacy/swift`.
import AppKit
import SwiftUI

struct NoStore: SecretStoring {
    func load() throws -> [UUID: String] { [:] }
    func save(_ secrets: [UUID: String]) throws {}
    func delete() throws {}
}

let names = ["GitHub", "Google", "Acme", "ACME", "Ñandú", "Banco del Sur", " Spaces ", "日本", "", "me",
             "ana@example.com", "Épica"]

func describe(_ a: Account, _ folders: [Folder]) -> String {
    let folder = folders.first { $0.id == a.folderID }?.name ?? "-"
    return "\(a.issuer)|\(a.name)|\(a.secret)|\(a.kind.rawValue)|\(a.algorithm.rawValue)|\(a.digits)|\(a.period)|\(a.counter)|\(a.isFavorite)|\(folder)"
}

func describeAll(_ store: AccountStore) -> String {
    let accounts = store.accounts.map {
        "\($0.id.uuidString)|\(describe($0, store.folders))|" + String(format: "%.3f", $0.createdAt.timeIntervalSinceReferenceDate)
    }
    return (accounts + store.folders.map(\.name)).joined(separator: ";")
}

func apply(_ store: AccountStore, _ step: String, _ a: Int, _ b: Int, _ backup: String) {
    let account = store.accounts.isEmpty ? nil : store.accounts[a % store.accounts.count]
    let folder = store.folders.isEmpty ? nil : store.folders[b % store.folders.count]
    switch step {
    case "add":
        store.addIfNew(Account(issuer: names[a % names.count], name: "\(names[b % names.count])\(a % 7)", secret: "JBSWY3DPEHPK3PXP"))
    case "newFolder": store.addFolder(named: names[a % names.count])
    case "merge": store.merge(try! LastPassImporter.parse(Data(backup.utf8)))
    case "favorite": if let account { store.toggleFavorite(account.id) }
    case "folder": if let account { store.setFolder(folder?.id, for: account.id) }
    case "next": if let account { store.incrementCounter(account.id) }
    case "delete": if let account { store.delete(account.id) }
    case "move":
        guard let account, let section = store.sections(query: "").first(where: { $0.accounts.contains(account) }) else { return }
        let from = section.accounts.firstIndex(of: account)!
        let to = min(b % 9, section.accounts.count - 1)
        store.move(in: section.id, from: IndexSet(integer: from), to: to > from ? to + 1 : to)
    case "deleteFolder": if let folder { store.deleteFolder(folder.id) }
    case "renameFolder": if let folder { store.renameFolder(folder.id, to: names[a % names.count]) }
    case "moveFolder":
        guard let folder else { return }
        let from = store.folders.firstIndex(of: folder)!
        let to = min(a % 5, store.folders.count - 1)
        store.moveFolder(from: IndexSet(integer: from), to: to > from ? to + 1 : to)
    default: break
    }
}

func run(_ input: [String: Any], _ folder: URL) -> String {
    let text = { (key: String) in input[key] as? String ?? "" }
    let number = { (key: String) in (input[key] as! NSNumber).intValue }
    switch text("case") {
    case "code":
        let account = Account(issuer: "", name: "", secret: text("secret"), kind: OTPKind(rawValue: text("kind"))!,
                              algorithm: OTPAlgorithm(rawValue: text("algorithm"))!, digits: number("digits"),
                              period: number("period"), counter: number("counter"))
        let date = Date(timeIntervalSince1970: (input["time"] as! NSNumber).doubleValue)
        let left = String(format: "%.3f", OTP.secondsRemaining(period: account.period, at: date))
        return "\(OTP.code(for: account, at: date) ?? "-") \(left) \(Base32.normalize(text("secret")))"
    case "link":
        do { return describe(try OTPAuthURI.parse(text("text")), []) } catch { return "\(error)".lowercased() }
    case "backup":
        let result = try! LastPassImporter.parse(Data(text("text").utf8))
        return "\(result.skipped) " + result.accounts.map { describe($0, result.folders) }.joined(separator: ";")
    case "badge":
        let style = BrandStyle.make(for: text("text"))
        let color = NSColor(style.background).usingColorSpace(.sRGB)!
        let channel = { (value: CGFloat) in Int((value * 255).rounded()) }
        let hex = channel(color.redComponent) << 16 | channel(color.greenComponent) << 8 | channel(color.blueComponent)
        return String(format: "%06X", hex) + " \(style.foreground != .white)"
    default:
        let store = AccountStore(fileURL: folder.appendingPathComponent("swift-\(number("seed")).json"), secretStore: NoStore(), useSecretStore: false)
        store.setUseSecretStore(false)
        for step in input["steps"] as! [[Any]] {
            apply(store, step[0] as! String, (step[1] as! NSNumber).intValue, (step[2] as! NSNumber).intValue, text("backup"))
        }
        return store.sections(query: text("query")).map { section in
            let name: String
            if case .folder(let id) = section.kind { name = store.folderName(id)! } else { name = section.id }
            return "[\(name)] " + section.accounts.map { describe($0, store.folders) }.joined(separator: ";")
        }.joined(separator: " ")
    }
}

let folder = URL(fileURLWithPath: CommandLine.arguments[2])
if CommandLine.arguments[1] == "run" {
    while let line = readLine() {
        print(run(try! JSONSerialization.jsonObject(with: Data(line.utf8)) as! [String: Any], folder))
    }
} else {
    let files = try! FileManager.default.contentsOfDirectory(atPath: folder.path)
    for name in files.filter({ $0.hasPrefix(CommandLine.arguments[3]) }).sorted() {
        let store = AccountStore(fileURL: folder.appendingPathComponent(name), secretStore: NoStore(), useSecretStore: false)
        store.load()
        print(describeAll(store))
    }
}
