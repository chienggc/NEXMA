import Foundation
import XCTest

public class DeviceActions {

    private let app: XCUIApplication
    private let resolver: ElementResolver

    public init(app: XCUIApplication, resolver: ElementResolver) {
        self.app = app
        self.resolver = resolver
    }

    // MARK: - Scroll to element

    public func scrollToElement(strategy: String, value: String, name: String? = nil,
                                maxSwipes: Int = 5, direction: String = "up") throws -> ElementData {
        return try resolver.scrollToElement(strategy: strategy, value: value, name: name,
                                             maxSwipes: maxSwipes, direction: direction)
    }

    // MARK: - Wait for screen

    public func waitForScreen(indicatorStrategy: String, indicatorValue: String,
                               timeoutMs: Int = 10000) throws -> Bool {
        let deadline = Date().addingTimeInterval(Double(timeoutMs) / 1000.0)
        while Date() < deadline {
            let results = resolver.resolve(strategy: indicatorStrategy, value: indicatorValue)
            if !results.isEmpty && results[0].visible { return true }
            Thread.sleep(forTimeInterval: 0.3)
        }
        throw AdapterError.timeout(
            "Screen not visible after \(timeoutMs)ms (indicator: \(indicatorStrategy)='\(indicatorValue)')"
        )
    }

    // MARK: - Clear and fill

    public func clearAndFill(element: XCUIElement, text: String) {
        element.tap()
        element.clearAndType(text)
    }

    // MARK: - Tap and wait

    public func tapAndWait(element: XCUIElement, waitForStrategy: String, waitForValue: String,
                            timeoutMs: Int = 5000) throws {
        element.tap()
        let _ = try resolver.waitForElement(strategy: waitForStrategy, value: waitForValue,
                                             timeoutMs: timeoutMs)
    }

    // MARK: - Dismiss keyboard

    public func dismissKeyboard() {
        if app.keyboards.count > 0 {
            if app.toolbars.buttons["Done"].exists {
                app.toolbars.buttons["Done"].tap()
            } else if app.toolbars.buttons["Return"].exists {
                app.toolbars.buttons["Return"].tap()
            } else {
                let screenCenter = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.1))
                screenCenter.tap()
            }
        }
    }

    // MARK: - Screenshot with highlight

    public func takeScreenshot() -> Data {
        let screenshot = app.screenshot()
        return screenshot.pngRepresentation
    }

    // MARK: - App state helpers

    public func waitForAppReady(bundleId: String? = nil, timeoutMs: Int = 10000) throws {
        let targetApp = bundleId.map { XCUIApplication(bundleIdentifier: $0) } ?? app
        let deadline = Date().addingTimeInterval(Double(timeoutMs) / 1000.0)
        while Date() < deadline {
            if targetApp.state == .runningForeground { return }
            Thread.sleep(forTimeInterval: 0.2)
        }
        throw AdapterError.timeout("App not ready after \(timeoutMs)ms")
    }

    // MARK: - Alert handling

    public func handleAlert(action: String = "accept") throws {
        let alert = app.alerts.firstMatch
        guard alert.exists else {
            throw AdapterError.elementNotFound("No alert visible")
        }
        switch action.lowercased() {
        case "accept":
            let buttons = alert.buttons
            if buttons["OK"].exists { buttons["OK"].tap() }
            else if buttons["Allow"].exists { buttons["Allow"].tap() }
            else if buttons["Yes"].exists { buttons["Yes"].tap() }
            else { buttons.element(boundBy: buttons.count - 1).tap() }
        case "dismiss", "cancel":
            let buttons = alert.buttons
            if buttons["Cancel"].exists { buttons["Cancel"].tap() }
            else if buttons["Don't Allow"].exists { buttons["Don't Allow"].tap() }
            else if buttons["No"].exists { buttons["No"].tap() }
            else { buttons.element(boundBy: 0).tap() }
        default:
            let button = alert.buttons[action]
            guard button.exists else {
                throw AdapterError.elementNotFound("Alert button '\(action)' not found")
            }
            button.tap()
        }
    }
}
