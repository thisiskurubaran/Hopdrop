import Foundation

struct BridgeError: LocalizedError {
    let errorDescription: String?
}

enum Bridge {
    /// May block, so call it off the main thread.
    @discardableResult
    static func call(_ command: [String: Any]) throws -> Data {
        let json = String(decoding: try JSONSerialization.data(withJSONObject: command), as: UTF8.self)
        let reply = hopdrop_call(json)
        defer { hopdrop_free(reply) }
        return Data(String(cString: reply).utf8)
    }

    static func run(_ command: [String: Any]) throws {
        let reply = try JSONDecoder().decode(Reply<Ignored>.self, from: call(command))
        if let error = reply.error { throw BridgeError(errorDescription: error) }
    }

    static func history() throws -> [Received] {
        try JSONDecoder().decode(Reply<[Received]>.self, from: call(["do": "history"])).ok ?? []
    }

    static func networks() throws -> [NetworkCard] {
        try JSONDecoder().decode(Reply<[NetworkCard]>.self, from: call(["do": "networks"])).ok ?? []
    }

    static let site = "https://thisiskurubaran.github.io/Hopdrop/"
    static let source = "https://github.com/thisiskurubaran/Hopdrop"
    static let privacyPolicy = URL(string: site + "privacy/")!

    static func help() throws -> [HelpPage] {
        try JSONDecoder().decode(Reply<[HelpPage]>.self, from: call(["do": "help"])).ok ?? []
    }

    static func words(_ wanted: [String]) throws -> Words.Pack {
        try JSONDecoder().decode(Reply<Words.Pack>.self, from: call(["do": "words", "prefer": wanted])).ok ?? Words.Pack()
    }

    static func status() throws -> Status? {
        try JSONDecoder().decode(Reply<Status>.self, from: call(["do": "status"])).ok
    }
}

/// Accepts any answer.
private struct Ignored: Decodable {
    init(from decoder: Decoder) {}
}

private struct Reply<T: Decodable>: Decodable {
    let ok: T?
    let error: String?
}

/// A network that this device is connected to.
struct NetworkCard: Decodable, Identifiable {
    var id: String
    var name: String
    var ip: String
}

struct HelpPage: Decodable, Identifiable, Hashable {
    var id: String
    var title: String
    var sections: [Part]

    struct Part: Decodable, Hashable {
        var title: String
        var text: String
    }
}

struct Status: Decodable, Equatable {
    var device: String
    var kind: String
    var model: String
    /// Ours on this network, or empty.
    var address: String
    var port: Int?
    /// What the user chose, or null.
    var own_port: Int?
    var network: String?
    var search_ms: Int
    var accept_all: Bool
    /// What new devices must know before they may send.
    var pin: String?
    /// Whether receiving is off.
    var hidden: Bool
    var pin_question: PinQuestion?
    var local_only: Bool
    var progress: Progress
    var code: String
    var invite: Invite?
    var nearby: [Device]
    var paired: [Device]
    var favorites: [Device]
    /// Present while a web link is open.
    var link: Link?
    var scanning: Bool
    var auto_accept: Bool
    var keep_history: Bool
    /// Changes whenever the history does.
    var history: UInt64
    var folder: String
    /// Whether the user chose the folder.
    var own_folder: Bool

    @MainActor var folderName: String {
        own_folder ? URL(filePath: folder).lastPathComponent : Model.folderName
    }

    /// Nearby devices that are not favorites.
    var others: [Device] { nearby.filter { device in !favorites.contains { $0.id == device.id } } }

    /// Paired devices that are in neither of the other lists.
    var elsewhere: [Device] {
        local_only ? [] : paired.filter { device in !(nearby + favorites).contains { $0.id == device.id } }
    }
}

struct Link: Decodable, Equatable {
    var pin: String?
    /// People waiting to be let in.
    var visitors: [Visitor]
    var secure: Bool
    /// What came in, or null if the link offers something instead.
    var arrived: [Arrived]?
    var incoming: Incoming?

    struct Arrived: Decodable, Equatable {
        var title: String
        var peer: String
        var text: String?
    }

    struct Incoming: Decodable, Equatable {
        var title: String
        var bytes: Int64
        var size: Int64
    }
}

/// A device that we send to wants its PIN.
struct PinQuestion: Decodable, Equatable {
    var id: UInt64
    var peer: String
    var wrong: Bool
}

struct Visitor: Decodable, Equatable, Identifiable {
    var id: UInt64
    var name: String
}

struct Device: Decodable, Equatable, Identifiable {
    var id: String
    var name: String
    /// Such as "phone", or empty if unknown.
    var kind: String
    var model: String
}

struct Invite: Decodable, Equatable, Identifiable {
    var id: UInt64
    var peer: String
    var paired: Bool
    var summary: Summary
    /// Empty if there are too many to choose from.
    var files: [File]

    struct File: Decodable, Equatable {
        var path: String
        var size: Int64
    }
}

struct Summary: Decodable, Equatable {
    var title: String
    var files: Int
    var size: Int64
    var is_text: Bool
}

struct Recipient: Decodable, Equatable {
    var name: String
    var state: Progress.State
}

struct Progress: Decodable, Equatable {
    enum State: String, Decodable {
        case idle, preparing, waiting, connecting, transferring, reconnecting, done, failed
    }
    var state: State
    var sending: Bool
    var peer: String
    var title: String
    var size: Int64
    var bytes: Int64
    var resumed_from: Int64
    var route: String
    var message: String
    var saved: [String]
    var text: String?
    /// Filled in when sending to several devices.
    var recipients: [Recipient]

    var busy: Bool { ![.idle, .done, .failed].contains(state) }
}
