import Foundation

// MARK: - Request / Response

public struct AdapterRequest: Codable {
    public let protocolVersion: String
    public let sessionId: String
    public let requestId: String
    public let command: String
    public let payload: [String: AnyCodable]

    public init(protocolVersion: String = "1", sessionId: String, requestId: String,
                command: String, payload: [String: AnyCodable] = [:]) {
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
    public let error: ErrorPayload?

    public init(requestId: String, success: Bool, data: AnyCodable? = nil, error: ErrorPayload? = nil) {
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
        AdapterResponse(requestId: requestId, success: false, error: ErrorPayload(code: code, message: message))
    }
}

public struct ErrorPayload: Codable {
    public let code: String
    public let message: String
}

// MARK: - Element data

public struct ElementData: Codable {
    public let elementId: String
    public let text: String?
    public let label: String?
    public let role: String?
    public let testId: String?
    public let placeholder: String?
    public let value: String?
    public let bounds: BoundsData?
    public let enabled: Bool
    public let visible: Bool
    public let isHittable: Bool
    public let accessibilityTraits: [String]?

    public init(elementId: String, text: String?, label: String?, role: String?,
                testId: String?, placeholder: String?, value: String?,
                bounds: BoundsData?, enabled: Bool, visible: Bool,
                isHittable: Bool, accessibilityTraits: [String]? = nil) {
        self.elementId = elementId
        self.text = text
        self.label = label
        self.role = role
        self.testId = testId
        self.placeholder = placeholder
        self.value = value
        self.bounds = bounds
        self.enabled = enabled
        self.visible = visible
        self.isHittable = isHittable
        self.accessibilityTraits = accessibilityTraits
    }
}

public struct BoundsData: Codable {
    public let x: Double
    public let y: Double
    public let width: Double
    public let height: Double

    public init(x: Double, y: Double, width: Double, height: Double) {
        self.x = x; self.y = y; self.width = width; self.height = height
    }

    public init(frame: CGRect) {
        self.x = Double(frame.origin.x)
        self.y = Double(frame.origin.y)
        self.width = Double(frame.size.width)
        self.height = Double(frame.size.height)
    }
}

// MARK: - UI hierarchy

public struct UiSnapshotData: Codable {
    public let timestamp: String
    public let root: UiElementNode
}

public struct UiElementNode: Codable {
    public let id: String?
    public let text: String?
    public let label: String?
    public let role: String?
    public let testId: String?
    public let placeholder: String?
    public let value: String?
    public let bounds: BoundsData?
    public let enabled: Bool
    public let visible: Bool
    public let isHittable: Bool
    public let children: [UiElementNode]
}

// MARK: - Error codes

public enum ErrorCode {
    public static let elementNotFound = "ELEMENT_NOT_FOUND"
    public static let ambiguousLocator = "AMBIGUOUS_LOCATOR"
    public static let timeout = "TIMEOUT"
    public static let sessionError = "SESSION_ERROR"
    public static let commandFailed = "COMMAND_FAILED"
    public static let invalidRequest = "INVALID_REQUEST"
    public static let appNotFound = "APP_NOT_FOUND"
    public static let platformNotSupported = "PLATFORM_NOT_SUPPORTED"
    public static let staleElement = "STALE_ELEMENT"
}

// MARK: - AnyCodable

public struct AnyCodable: Codable, CustomStringConvertible {
    public let value: Any

    public init(_ value: Any) { self.value = value }

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            value = NSNull()
        } else if let b = try? container.decode(Bool.self) {
            value = b
        } else if let i = try? container.decode(Int.self) {
            value = i
        } else if let d = try? container.decode(Double.self) {
            value = d
        } else if let s = try? container.decode(String.self) {
            value = s
        } else if let arr = try? container.decode([AnyCodable].self) {
            value = arr.map { $0.value }
        } else if let dict = try? container.decode([String: AnyCodable].self) {
            value = dict.mapValues { $0.value }
        } else {
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Unsupported type")
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch value {
        case is NSNull:         try container.encodeNil()
        case let b as Bool:     try container.encode(b)
        case let i as Int:      try container.encode(i)
        case let d as Double:   try container.encode(d)
        case let s as String:   try container.encode(s)
        case let a as [Any]:    try container.encode(a.map { AnyCodable($0) })
        case let d as [String: Any]: try container.encode(d.mapValues { AnyCodable($0) })
        default:                try container.encodeNil()
        }
    }

    public var stringValue: String?  { value as? String }
    public var intValue: Int?        { value as? Int }
    public var doubleValue: Double?  { value as? Double }
    public var boolValue: Bool?      { value as? Bool }
    public var arrayValue: [Any]?    { value as? [Any] }
    public var dictValue: [String: Any]? { value as? [String: Any] }

    public var description: String { "\(value)" }
}
