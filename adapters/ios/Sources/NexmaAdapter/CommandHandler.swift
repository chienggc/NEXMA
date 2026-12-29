import Foundation
import XCTest

public class CommandHandler {

    private let app: XCUIApplication
    private let resolver: ElementResolver
    private let hierarchy: HierarchyWalker
    private let encoder: JSONEncoder = {
        let e = JSONEncoder()
        e.outputFormatting = .sortedKeys
        return e
    }()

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
            return .fail(requestId: request.requestId,
                         code: errorCode(for: error),
                         message: error.localizedDescription)
        }
    }

    // MARK: - Dispatch

    private func dispatch(_ request: AdapterRequest) throws -> AnyCodable? {
        let p = request.payload
        switch request.command {
        case "ping":            return AnyCodable(["pong": true])
        case "findElement":     return try handleFindElement(p)
        case "waitForElement":  return try handleWaitForElement(p)
        case "scrollTo":        return try handleScrollTo(p)
        case "tap":             try handleTap(p);           return nil
        case "fill":            try handleFill(p);          return nil
        case "clearText":       try handleClearText(p);     return nil
        case "longPress":       try handleLongPress(p);     return nil
        case "swipe":           try handleSwipe(p);         return nil
        case "screenshot":      return try handleScreenshot()
        case "launch":          try handleLaunch(p);        return nil
        case "terminate":       try handleTerminate(p);     return nil
        case "getHierarchy":    return try handleGetHierarchy(p)
        case "isVisible":       return try handleIsVisible(p)
        case "isEnabled":       return try handleIsEnabled(p)
        case "getText":         return try handleGetText(p)
        case "pressBack":       try handlePressBack();      return nil
        case "pressHome":       try handlePressHome();      return nil
        case "setOrientation":  try handleSetOrientation(p); return nil
        case "shake":           try handleShake();          return nil
        case "dismissKeyboard": try handleDismissKeyboard(); return nil
        case "shutdown":        return AnyCodable(["shutdown": true])
        default:
            throw AdapterError.invalidRequest("Unknown command: \(request.command)")
        }
    }

    // MARK: - Find / Wait / Scroll

    private func handleFindElement(_ p: [String: AnyCodable]) throws -> AnyCodable {
        let (strategy, value, name) = try extractLocator(p)
        let strict = p["strict"]?.boolValue ?? true
        let elements = resolver.resolve(strategy: strategy, value: value, name: name)
        if elements.isEmpty {
            throw AdapterError.elementNotFound("No element: \(strategy)='\(value)'")
        }
        if strict && elements.count > 1 {
            throw AdapterError.ambiguousLocator("\(elements.count) matched: \(strategy)='\(value)'")
        }
        return try encodeToAnyCodable(elements)
    }

    private func handleWaitForElement(_ p: [String: AnyCodable]) throws -> AnyCodable {
        let (strategy, value, name) = try extractLocator(p)
        let timeout = p["timeout"]?.intValue ?? 10000
        let el = try resolver.waitForElement(strategy: strategy, value: value, name: name, timeoutMs: timeout)
        return try encodeToAnyCodable([el])
    }

    private func handleScrollTo(_ p: [String: AnyCodable]) throws -> AnyCodable {
        let (strategy, value, name) = try extractLocator(p)
        let maxSwipes = p["maxSwipes"]?.intValue ?? 5
        let direction = p["direction"]?.stringValue ?? "up"
        let el = try resolver.scrollToElement(strategy: strategy, value: value, name: name,
                                               maxSwipes: maxSwipes, direction: direction)
        return try encodeToAnyCodable([el])
    }

    // MARK: - Actions

    private func handleTap(_ p: [String: AnyCodable]) throws {
        if let eid = p["elementId"]?.stringValue {
            guard let el = resolver.getElement(eid) else {
                throw AdapterError.staleElement(eid)
            }
            el.tap()
            return
        }
        let (strategy, value, name) = try extractLocator(p)
        let el = try resolver.waitForElement(strategy: strategy, value: value, name: name,
                                              timeoutMs: p["timeout"]?.intValue ?? 5000)
        guard let xcEl = resolver.getElement(el.elementId) else { throw AdapterError.staleElement(el.elementId) }
        xcEl.tap()
    }

    private func handleFill(_ p: [String: AnyCodable]) throws {
        guard let text = p["text"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'text'")
        }
        let xcEl = try resolveXCElement(p)
        xcEl.tap()
        xcEl.clearAndType(text)
    }

    private func handleClearText(_ p: [String: AnyCodable]) throws {
        let xcEl = try resolveXCElement(p)
        xcEl.tap()
        xcEl.clearAllText()
    }

    private func handleLongPress(_ p: [String: AnyCodable]) throws {
        let durationSec = Double(p["durationMs"]?.intValue ?? 1000) / 1000.0
        if let eid = p["elementId"]?.stringValue {
            guard let el = resolver.getElement(eid) else { throw AdapterError.staleElement(eid) }
            el.press(forDuration: durationSec)
            return
        }
        if let x = p["x"]?.intValue, let y = p["y"]?.intValue {
            let coord = app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y))
            coord.press(forDuration: durationSec)
            return
        }
        throw AdapterError.invalidRequest("longPress requires 'elementId' or 'x'/'y'")
    }

    private func handleSwipe(_ p: [String: AnyCodable]) throws {
        if let startX = p["startX"]?.intValue, let startY = p["startY"]?.intValue,
           let endX = p["endX"]?.intValue, let endY = p["endY"]?.intValue {
            let start = app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: startX, dy: startY))
            let end = app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: endX, dy: endY))
            let duration = Double(p["durationMs"]?.intValue ?? 300) / 1000.0
            start.press(forDuration: duration, thenDragTo: end)
            return
        }
        let direction = p["direction"]?.stringValue ?? "up"
        switch direction.lowercased() {
        case "up":    app.swipeUp()
        case "down":  app.swipeDown()
        case "left":  app.swipeLeft()
        case "right": app.swipeRight()
        default:      app.swipeUp()
        }
    }

    // MARK: - Queries

    private func handleIsVisible(_ p: [String: AnyCodable]) throws -> AnyCodable {
        if let eid = p["elementId"]?.stringValue {
            guard let el = resolver.getElement(eid) else { return AnyCodable(false) }
            return AnyCodable(el.exists && el.isHittable)
        }
        let (strategy, value, name) = try extractLocator(p)
        let results = resolver.resolve(strategy: strategy, value: value, name: name)
        return AnyCodable(!results.isEmpty && results[0].visible)
    }

    private func handleIsEnabled(_ p: [String: AnyCodable]) throws -> AnyCodable {
        if let eid = p["elementId"]?.stringValue {
            guard let el = resolver.getElement(eid) else { return AnyCodable(false) }
            return AnyCodable(el.isEnabled)
        }
        let (strategy, value, name) = try extractLocator(p)
        let results = resolver.resolve(strategy: strategy, value: value, name: name)
        return AnyCodable(!results.isEmpty && results[0].enabled)
    }

    private func handleGetText(_ p: [String: AnyCodable]) throws -> AnyCodable {
        let xcEl = try resolveXCElement(p)
        let text = (xcEl.value as? String) ?? xcEl.label
        return AnyCodable(text)
    }

    // MARK: - App lifecycle

    private func handleScreenshot() throws -> AnyCodable {
        let screenshot = app.screenshot()
        let pngData = screenshot.pngRepresentation
        return AnyCodable(["data": pngData.base64EncodedString(), "format": "png"])
    }

    private func handleLaunch(_ p: [String: AnyCodable]) throws {
        resolver.invalidateCache()
        if let bundleId = p["appId"]?.stringValue {
            let targetApp = XCUIApplication(bundleIdentifier: bundleId)
            if let envDict = p["environment"]?.dictValue as? [String: String] {
                targetApp.launchEnvironment = envDict
            }
            if let argsArr = p["arguments"]?.arrayValue as? [String] {
                targetApp.launchArguments = argsArr
            }
            targetApp.launch()
        } else {
            app.launch()
        }
    }

    private func handleTerminate(_ p: [String: AnyCodable]) throws {
        resolver.invalidateCache()
        if let bundleId = p["appId"]?.stringValue {
            XCUIApplication(bundleIdentifier: bundleId).terminate()
        } else {
            app.terminate()
        }
    }

    private func handleGetHierarchy(_ p: [String: AnyCodable]) throws -> AnyCodable {
        let maxDepth = p["maxDepth"]?.intValue ?? 20
        let includeSystem = p["includeSystemElements"]?.boolValue ?? false
        let snapshot = hierarchy.dump(maxDepth: maxDepth, includeSystemElements: includeSystem)
        return try encodeToAnyCodable(snapshot)
    }

    // MARK: - Device actions

    private func handlePressBack() throws {
        let navBars = app.navigationBars
        guard navBars.count > 0 else {
            throw AdapterError.commandFailed("No navigation bar visible for back press")
        }
        let backButton = navBars.firstMatch.buttons.firstMatch
        guard backButton.exists else {
            throw AdapterError.commandFailed("No back button found in navigation bar")
        }
        backButton.tap()
    }

    private func handlePressHome() throws {
        XCUIDevice.shared.press(.home)
    }

    private func handleSetOrientation(_ p: [String: AnyCodable]) throws {
        guard let orientation = p["orientation"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'orientation'")
        }
        switch orientation.lowercased() {
        case "portrait":            XCUIDevice.shared.orientation = .portrait
        case "portraitupsidedown":  XCUIDevice.shared.orientation = .portraitUpsideDown
        case "landscapeleft":       XCUIDevice.shared.orientation = .landscapeLeft
        case "landscaperight":      XCUIDevice.shared.orientation = .landscapeRight
        default:
            throw AdapterError.invalidRequest("Unknown orientation: \(orientation)")
        }
    }

    private func handleShake() throws {
        // siri remote shake is not widely supported; use the standard perform approach
        // Note: .shake is not available on all simulators
        XCUIDevice.shared.press(.home)
        Thread.sleep(forTimeInterval: 0.2)
        app.activate()
    }

    private func handleDismissKeyboard() throws {
        if app.keyboards.count > 0 {
            app.toolbars.buttons["Done"].tap()
            if app.keyboards.count > 0 {
                app.tap()
            }
        }
    }

    // MARK: - Helpers

    private func extractLocator(_ p: [String: AnyCodable]) throws -> (String, String, String?) {
        guard let strategy = p["strategy"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'strategy'")
        }
        guard let value = p["value"]?.stringValue else {
            throw AdapterError.invalidRequest("Missing 'value'")
        }
        return (strategy, value, p["name"]?.stringValue)
    }

    private func resolveXCElement(_ p: [String: AnyCodable]) throws -> XCUIElement {
        if let eid = p["elementId"]?.stringValue {
            guard let el = resolver.getElement(eid) else { throw AdapterError.staleElement(eid) }
            return el
        }
        let (strategy, value, name) = try extractLocator(p)
        let elData = try resolver.waitForElement(strategy: strategy, value: value, name: name,
                                                  timeoutMs: p["timeout"]?.intValue ?? 5000)
        guard let el = resolver.getElement(elData.elementId) else {
            throw AdapterError.staleElement(elData.elementId)
        }
        return el
    }

    private func encodeToAnyCodable<T: Encodable>(_ value: T) throws -> AnyCodable {
        let data = try encoder.encode(value)
        let json = try JSONSerialization.jsonObject(with: data)
        return AnyCodable(json)
    }

    private func errorCode(for error: Error) -> String {
        guard let ae = error as? AdapterError else { return ErrorCode.commandFailed }
        switch ae {
        case .elementNotFound:  return ErrorCode.elementNotFound
        case .ambiguousLocator: return ErrorCode.ambiguousLocator
        case .invalidRequest:   return ErrorCode.invalidRequest
        case .timeout:          return ErrorCode.timeout
        case .staleElement:     return ErrorCode.staleElement
        case .commandFailed:    return ErrorCode.commandFailed
        }
    }
}

// MARK: - Error

public enum AdapterError: LocalizedError {
    case elementNotFound(String)
    case ambiguousLocator(String)
    case invalidRequest(String)
    case timeout(String)
    case staleElement(String)
    case commandFailed(String)

    public var errorDescription: String? {
        switch self {
        case .elementNotFound(let m), .ambiguousLocator(let m), .invalidRequest(let m),
             .timeout(let m), .staleElement(let m), .commandFailed(let m):
            return m
        }
    }
}

// MARK: - XCUIElement helpers

extension XCUIElement {
    func clearAllText() {
        guard let currentValue = self.value as? String, !currentValue.isEmpty else { return }
        let selectAll = String(repeating: XCUIKeyboardKey.delete.rawValue, count: currentValue.count)
        self.typeText(selectAll)
    }

    func clearAndType(_ newText: String) {
        clearAllText()
        typeText(newText)
    }
}
