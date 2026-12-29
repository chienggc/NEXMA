import Foundation
import XCTest

public class CommandHandler {

    private let app: XCUIApplication
    private let resolver: ElementResolver
    private let hierarchy: HierarchyWalker
    private let encoder = JSONEncoder()

    public init(app: XCUIApplication) {
        self.app = app
        self.resolver = ElementResolver(app: app)
        self.hierarchy = HierarchyWalker(app: app)
    }

    public func handle(_ request: AdapterRequest) -> AdapterResponse {
        do {
            let data = try dispatch(request)
            return .ok(requestId: request.requestId, data: data)
        } catch {
            let code = errorCode(for: error)
            return .fail(requestId: request.requestId, code: code, message: error.localizedDescription)
        }
    }

    private func dispatch(_ request: AdapterRequest) throws -> AnyCodable? {
        switch request.command {
        case "findElement":
            return try handleFindElement(request.payload)
        case "tap":
            try handleTap(request.payload)
            return nil
        case "fill":
            try handleFill(request.payload)
            return nil
        case "swipe":
            try handleSwipe(request.payload)
            return nil
        case "screenshot":
            return try handleScreenshot()
        case "launch":
            try handleLaunch(request.payload)
            return nil
        case "terminate":
            try handleTerminate(request.payload)
            return nil
        case "getHierarchy":
            return try handleGetHierarchy()
        case "clearText":
            try handleClearText(request.payload)
            return nil
        case "longPress":
            try handleLongPress(request.payload)
            return nil
        default:
            throw AdapterError.invalidRequest("Unknown command: \(request.command)")
        }
    }

    private func handleFindElement(_ payload: [String: AnyCodable]) throws -> AnyCodable {
        guard let strategy = payload["strategy"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'strategy'")
        }
        guard let value = payload["value"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'value'")
        }
        let name = payload["name"]?.stringValue

        let elements = resolver.resolve(strategy: strategy, value: value, name: name)
        if elements.isEmpty {
            throw AdapterError.elementNotFound("No element found: \(strategy)='\(value)'")
        }
        if elements.count > 1, payload["strict"]?.boolValue == true {
            throw AdapterError.ambiguousLocator("\(elements.count) elements matched: \(strategy)='\(value)'")
        }

        let data = try encoder.encode(elements.count == 1 ? [elements[0]] : elements)
        let json = try JSONSerialization.jsonObject(with: data)
        return AnyCodable(json)
    }

    private func handleTap(_ payload: [String: AnyCodable]) throws {
        if let elementId = payload["elementId"]?.stringValue {
            guard let element = resolver.getElement(elementId) else {
                throw AdapterError.elementNotFound("Stale element: \(elementId)")
            }
            element.tap()
            return
        }
        if let x = payload["x"]?.intValue, let y = payload["y"]?.intValue {
            let coordinate = app.coordinate(withNormalizedOffset: .zero)
                .withOffset(CGVector(dx: x, dy: y))
            coordinate.tap()
            return
        }
        throw AdapterError.invalidRequest("tap requires 'elementId' or 'x'/'y'")
    }

    private func handleFill(_ payload: [String: AnyCodable]) throws {
        guard let elementId = payload["elementId"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'elementId'")
        }
        guard let text = payload["text"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'text'")
        }
        guard let element = resolver.getElement(elementId) else {
            throw AdapterError.elementNotFound("Stale element: \(elementId)")
        }
        element.tap()
        element.clearText()
        element.typeText(text)
    }

    private func handleClearText(_ payload: [String: AnyCodable]) throws {
        guard let elementId = payload["elementId"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'elementId'")
        }
        guard let element = resolver.getElement(elementId) else {
            throw AdapterError.elementNotFound("Stale element: \(elementId)")
        }
        element.clearText()
    }

    private func handleSwipe(_ payload: [String: AnyCodable]) throws {
        let startX = payload["startX"]?.intValue ?? 0
        let startY = payload["startY"]?.intValue ?? 0
        let endX = payload["endX"]?.intValue ?? 0
        let endY = payload["endY"]?.intValue ?? 0

        let start = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: startX, dy: startY))
        let end = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: endX, dy: endY))
        start.press(forDuration: 0.05, thenDragTo: end)
    }

    private func handleLongPress(_ payload: [String: AnyCodable]) throws {
        let durationSec = Double(payload["durationMs"]?.intValue ?? 1000) / 1000.0
        if let elementId = payload["elementId"]?.stringValue {
            guard let element = resolver.getElement(elementId) else {
                throw AdapterError.elementNotFound("Stale element: \(elementId)")
            }
            element.press(forDuration: durationSec)
            return
        }
        if let x = payload["x"]?.intValue, let y = payload["y"]?.intValue {
            let coordinate = app.coordinate(withNormalizedOffset: .zero)
                .withOffset(CGVector(dx: x, dy: y))
            coordinate.press(forDuration: durationSec)
            return
        }
        throw AdapterError.invalidRequest("longPress requires 'elementId' or 'x'/'y'")
    }

    private func handleScreenshot() throws -> AnyCodable {
        let screenshot = app.screenshot()
        let pngData = screenshot.pngRepresentation
        let base64 = pngData.base64EncodedString()
        return AnyCodable(["data": base64, "format": "png"])
    }

    private func handleLaunch(_ payload: [String: AnyCodable]) throws {
        if let bundleId = payload["appId"]?.stringValue {
            let targetApp = XCUIApplication(bundleIdentifier: bundleId)
            targetApp.launch()
            resolver.clearCache()
        } else {
            app.launch()
            resolver.clearCache()
        }
    }

    private func handleTerminate(_ payload: [String: AnyCodable]) throws {
        if let bundleId = payload["appId"]?.stringValue {
            let targetApp = XCUIApplication(bundleIdentifier: bundleId)
            targetApp.terminate()
        } else {
            app.terminate()
        }
        resolver.clearCache()
    }

    private func handleGetHierarchy() throws -> AnyCodable {
        let snapshot = hierarchy.dump()
        let data = try encoder.encode(snapshot)
        let json = try JSONSerialization.jsonObject(with: data)
        return AnyCodable(json)
    }

    private func errorCode(for error: Error) -> String {
        guard let adapterError = error as? AdapterError else {
            return ErrorCode.commandFailed
        }
        switch adapterError {
        case .elementNotFound: return ErrorCode.elementNotFound
        case .ambiguousLocator: return ErrorCode.ambiguousLocator
        case .invalidRequest: return ErrorCode.invalidRequest
        case .commandFailed: return ErrorCode.commandFailed
        }
    }
}

public enum AdapterError: LocalizedError {
    case elementNotFound(String)
    case ambiguousLocator(String)
    case invalidRequest(String)
    case commandFailed(String)

    public var errorDescription: String? {
        switch self {
        case .elementNotFound(let msg),
             .ambiguousLocator(let msg),
             .invalidRequest(let msg),
             .commandFailed(let msg):
            return msg
        }
    }
}

extension XCUIElement {
    func clearText() {
        guard let currentValue = self.value as? String, !currentValue.isEmpty else { return }
        self.tap()
        let deleteString = String(repeating: XCUIKeyboardKey.delete.rawValue, count: currentValue.count)
        self.typeText(deleteString)
    }
}
