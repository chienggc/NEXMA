import Foundation
import XCTest

public class ElementResolver {

    private let app: XCUIApplication
    private var elementCache: [String: XCUIElement] = [:]

    public init(app: XCUIApplication) {
        self.app = app
    }

    public func resolve(strategy: String, value: String, name: String? = nil) -> [ElementData] {
        let query = buildQuery(strategy: strategy, value: value, name: name)
        let count = query.count

        var results: [ElementData] = []
        for i in 0..<count {
            let element = query.element(boundBy: i)
            if element.exists {
                results.append(cacheAndConvert(element))
            }
        }
        return results
    }

    public func getElement(_ elementId: String) -> XCUIElement? {
        return elementCache[elementId]
    }

    public func clearCache() {
        elementCache.removeAll()
    }

    private func buildQuery(strategy: String, value: String, name: String?) -> XCUIElementQuery {
        switch strategy {
        case "testId", "accessibilityId":
            return app.descendants(matching: .any).matching(identifier: value)

        case "text":
            return app.staticTexts.matching(NSPredicate(format: "label == %@", value))

        case "textContains":
            return app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", value))

        case "accessibilityLabel":
            return app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", value))

        case "placeholder":
            return app.textFields.matching(NSPredicate(format: "placeholderValue == %@", value))

        case "role":
            let elementType = roleToElementType(value)
            if let name = name {
                return app.descendants(matching: elementType).matching(NSPredicate(format: "label == %@", name))
            }
            return app.descendants(matching: elementType)

        default:
            return app.descendants(matching: .any).matching(identifier: value)
        }
    }

    private func roleToElementType(_ role: String) -> XCUIElement.ElementType {
        switch role.lowercased() {
        case "button": return .button
        case "textbox", "textfield": return .textField
        case "securetextfield": return .secureTextField
        case "statictext", "text", "label": return .staticText
        case "image": return .image
        case "switch", "toggle": return .switch
        case "slider": return .slider
        case "table", "list": return .table
        case "cell": return .cell
        case "scrollview": return .scrollView
        case "navigationbar": return .navigationBar
        case "tabbar": return .tabBar
        case "toolbar": return .toolbar
        case "alert": return .alert
        case "sheet": return .sheet
        case "checkbox": return .checkBox
        default: return .any
        }
    }

    private func cacheAndConvert(_ element: XCUIElement) -> ElementData {
        let id = UUID().uuidString
        elementCache[id] = element

        let frame = element.frame
        return ElementData(
            elementId: id,
            text: element.value as? String,
            label: element.label.isEmpty ? nil : element.label,
            role: String(describing: element.elementType),
            testId: element.identifier.isEmpty ? nil : element.identifier,
            placeholder: element.placeholderValue,
            bounds: BoundsData(
                x: Int(frame.origin.x),
                y: Int(frame.origin.y),
                width: Int(frame.size.width),
                height: Int(frame.size.height)
            ),
            enabled: element.isEnabled,
            visible: element.exists && frame.width > 0 && frame.height > 0
        )
    }
}
