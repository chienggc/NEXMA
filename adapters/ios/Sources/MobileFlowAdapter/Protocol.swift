import Foundation

public struct AdapterRequest: Codable {
    public let protocolVersion: String
    public let sessionId: String
    public let requestId: String
    public let command: String
    public let payload: [String: AnyCodable]

    public init(protocolVersion: String = "1", sessionId: String, requestId: String, command: String, payload: [String: AnyCodable] = [:]) {
        self.protocolVersion = protocolVersion
        self.sessionId = sessionId
        self.requestId = requestId
        self.command = command
        self.payload = payload
    }
}

public struct AdapterResponse: Codable {
    public let protocolVersion: String
    public let requestId: String
    public let success: Bool
    public let data: AnyCodable?
    public let error: ErrorData?

    public init(requestId: String, success: Bool, data: AnyCodable? = nil, error: ErrorData? = nil) {
        self.protocolVersion = "1"
        self.requestId = requestId
        self.success = success
        self.data = data
        self.error = error
    }

    public static func ok(requestId: String, data: AnyCodable? = nil) -> AdapterResponse {
        AdapterResponse(requestId: requestId, success: true, data: data)
    }

    public static func fail(requestId: String, code: String, message: String) -> AdapterResponse {
        AdapterResponse(requestId: requestId, success: false, error: ErrorData(code: code, message: message))
    }
}

public struct ErrorData: Codable {
    public let code: String
    public let message: String
}

public struct ElementData: Codable {
    public let elementId: String
    public let text: String?
    public let label: String?
    public let role: String?
    public let testId: String?
    public let placeholder: String?
    public let bounds: BoundsData?
    public let enabled: Bool
    public let visible: Bool
}

public struct BoundsData: Codable {
    public let x: Int
    public let y: Int
    public let width: Int
    public let height: Int
}

public struct UiSnapshotData: Codable {
    public let timestamp: String
    public let root: UiElementData
}

public struct UiElementData: Codable {
    public let id: String?
    public let text: String?
    public let label: String?
    public let role: String?
    public let testId: String?
    public let placeholder: String?
    public let bounds: BoundsData?
    public let enabled: Bool
    public let visible: Bool
    public let children: [UiElementData]
}

public enum ErrorCode {
    public static let elementNotFound = "ELEMENT_NOT_FOUND"
    public static let ambiguousLocator = "AMBIGUOUS_LOCATOR"
    public static let timeout = "TIMEOUT"
    public static let sessionError = "SESSION_ERROR"
    public static let commandFailed = "COMMAND_FAILED"
    public static let invalidRequest = "INVALID_REQUEST"
    public static let appNotFound = "APP_NOT_FOUND"
}

public struct AnyCodable: Codable {
    public let value: Any

    public init(_ value: Any) {
        self.value = value
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            value = NSNull()
        } else if let bool = try? container.decode(Bool.self) {
            value = bool
        } else if let int = try? container.decode(Int.self) {
            value = int
        } else if let double = try? container.decode(Double.self) {
            value = double
        } else if let string = try? container.decode(String.self) {
            value = string
        } else if let array = try? container.decode([AnyCodable].self) {
            value = array.map { $0.value }
        } else if let dict = try? container.decode([String: AnyCodable].self) {
            value = dict.mapValues { $0.value }
        } else {
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Unsupported type")
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch value {
        case is NSNull:
            try container.encodeNil()
        case let bool as Bool:
            try container.encode(bool)
        case let int as Int:
            try container.encode(int)
        case let double as Double:
            try container.encode(double)
        case let string as String:
            try container.encode(string)
        case let array as [Any]:
            try container.encode(array.map { AnyCodable($0) })
        case let dict as [String: Any]:
            try container.encode(dict.mapValues { AnyCodable($0) })
        default:
            try container.encodeNil()
        }
    }

    public var stringValue: String? { value as? String }
    public var intValue: Int? { value as? Int }
    public var boolValue: Bool? { value as? Bool }
}
