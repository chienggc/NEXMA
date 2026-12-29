import Foundation
import XCTest

public class ElementResolver {

    private let app: XCUIApplication
    private var elementCache: [String: XCUIElement] = [:]
    private let cacheLock = NSLock()

    public init(app: XCUIApplication) {
        self.app = app
    }

    // MARK: - Resolve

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

    public func resolveUnique(strategy: String, value: String, name: String? = nil) throws -> ElementData {
        let results = resolve(strategy: strategy, value: value, name: name)
        if results.isEmpty {
            throw AdapterError.elementNotFound(
                "No element found: \(strategy)='\(value)'\(name.map { " name='\($0)'" } ?? "")"
            )
        }
        if results.count > 1 {
            throw AdapterError.ambiguousLocator(
                "\(results.count) elements matched: \(strategy)='\(value)'. Use a more specific locator."
            )
        }
        return results[0]
    }

    // MARK: - Wait for element

    public func waitForElement(strategy: String, value: String, name: String? = nil,
                               timeoutMs: Int = 10000) throws -> ElementData {
        let query = buildQuery(strategy: strategy, value: value, name: name)
        let element = query.firstMatch
        let deadline = Date().addingTimeInterval(Double(timeoutMs) / 1000.0)

        while Date() < deadline {
            if element.exists {
                return cacheAndConvert(element)
            }
            Thread.sleep(forTimeInterval: 0.2)
        }

        throw AdapterError.timeout(
            "Timed out after \(timeoutMs)ms waiting for \(strategy)='\(value)'"
        )
    }

    // MARK: - Scroll to element

    public func scrollToElement(strategy: String, value: String, name: String? = nil,
                                maxSwipes: Int = 5, direction: String = "up") throws -> ElementData {
        let query = buildQuery(strategy: strategy, value: value, name: name)
        let element = query.firstMatch

        if element.exists && element.isHittable { return cacheAndConvert(element) }

        for _ in 0..<maxSwipes {
            switch direction.lowercased() {
            case "up":    app.swipeUp()
            case "down":  app.swipeDown()
            case "left":  app.swipeLeft()
            case "right": app.swipeRight()
            default:      app.swipeUp()
            }
            Thread.sleep(forTimeInterval: 0.3)
            if element.exists && element.isHittable { return cacheAndConvert(element) }
        }

        throw AdapterError.elementNotFound(
            "Could not find \(strategy)='\(value)' after scrolling \(maxSwipes) times \(direction)"
        )
    }

    // MARK: - Element cache

    public func getElement(_ elementId: String) -> XCUIElement? {
        cacheLock.lock()
        defer { cacheLock.unlock() }
        return elementCache[elementId]
    }

    public func invalidateCache() {
        cacheLock.lock()
        defer { cacheLock.unlock() }
        elementCache.removeAll()
    }

    // MARK: - Query building

    private func buildQuery(strategy: String, value: String, name: String?) -> XCUIElementQuery {
        switch strategy {
        case "testId", "accessibilityId":
            return app.descendants(matching: .any).matching(identifier: value)

        case "text":
            return app.staticTexts.matching(NSPredicate(format: "label == %@", value))

        case "textContains":
            return app.staticTexts.matching(NSPredicate(format: "label CONTAINS[cd] %@", value))

        case "accessibilityLabel":
            return app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", value))

        case "placeholder":
            let tfPredicate = NSPredicate(format: "placeholderValue == %@", value)
            return app.textFields.matching(tfPredicate)

        case "role":
            let elementType = roleToElementType(value)
            if let name = name {
                return app.descendants(matching: elementType)
                    .matching(NSPredicate(format: "label == %@ OR identifier == %@", name, name))
            }
            return app.descendants(matching: elementType)

        case "roleContains":
            let elementType = roleToElementType(value)
            if let name = name {
                return app.descendants(matching: elementType)
                    .matching(NSPredicate(format: "label CONTAINS[cd] %@", name))
            }
            return app.descendants(matching: elementType)

        case "predicate":
            return app.descendants(matching: .any).matching(NSPredicate(format: value))

        default:
            return app.descendants(matching: .any).matching(identifier: value)
        }
    }

    private func roleToElementType(_ role: String) -> XCUIElement.ElementType {
        switch role.lowercased() {
        case "button":                              return .button
        case "textbox", "textfield":                return .textField
        case "securetextfield", "password":         return .secureTextField
        case "statictext", "text", "label":         return .staticText
        case "image":                               return .image
        case "switch", "toggle":                    return .switch
        case "slider":                              return .slider
        case "stepper":                             return .stepper
        case "picker":                              return .picker
        case "datepicker":                          return .datePicker
        case "table", "list":                       return .table
        case "cell":                                return .cell
        case "collectionview":                      return .collectionView
        case "scrollview":                          return .scrollView
        case "webview":                             return .webView
        case "navigationbar":                       return .navigationBar
        case "tabbar":                              return .tabBar
        case "toolbar":                             return .toolbar
        case "alert":                               return .alert
        case "sheet", "actionsheet":                return .sheet
        case "dialog":                              return .dialog
        case "checkbox":                            return .checkBox
        case "radiobutton":                         return .radioButton
        case "link":                                return .link
        case "menu":                                return .menu
        case "menuitem":                            return .menuItem
        case "textarea", "textview":                return .textView
        case "progressindicator":                   return .progressIndicator
        case "activityindicator":                   return .activityIndicator
        case "segmentedcontrol":                    return .segmentedControl
        case "pageIndicator":                       return .pageIndicator
        case "map":                                 return .map
        default:                                    return .any
        }
    }

    // MARK: - Conversion

    private func cacheAndConvert(_ element: XCUIElement) -> ElementData {
        let id = UUID().uuidString
        cacheLock.lock()
        elementCache[id] = element
        cacheLock.unlock()

        let frame = element.frame
        return ElementData(
            elementId: id,
            text: element.value as? String,
            label: element.label.isEmpty ? nil : element.label,
            role: elementTypeToRole(element.elementType),
            testId: element.identifier.isEmpty ? nil : element.identifier,
            placeholder: element.placeholderValue,
            value: stringValue(of: element),
            bounds: BoundsData(frame: frame),
            enabled: element.isEnabled,
            visible: element.exists && frame.width > 0 && frame.height > 0,
            isHittable: element.isHittable
        )
    }

    private func stringValue(of element: XCUIElement) -> String? {
        if let s = element.value as? String, !s.isEmpty { return s }
        if !element.label.isEmpty { return element.label }
        return nil
    }

    private func elementTypeToRole(_ type: XCUIElement.ElementType) -> String {
        switch type {
        case .button:               return "button"
        case .textField:            return "textfield"
        case .secureTextField:      return "securetextfield"
        case .staticText:           return "statictext"
        case .image:                return "image"
        case .switch:               return "switch"
        case .slider:               return "slider"
        case .table:                return "table"
        case .cell:                 return "cell"
        case .collectionView:       return "collectionview"
        case .scrollView:           return "scrollview"
        case .webView:              return "webview"
        case .navigationBar:        return "navigationbar"
        case .tabBar:               return "tabbar"
        case .toolbar:              return "toolbar"
        case .alert:                return "alert"
        case .sheet:                return "sheet"
        case .dialog:               return "dialog"
        case .checkBox:             return "checkbox"
        case .radioButton:          return "radiobutton"
        case .link:                 return "link"
        case .textView:             return "textview"
        case .menu:                 return "menu"
        case .menuItem:             return "menuitem"
        case .picker:               return "picker"
        case .datePicker:           return "datepicker"
        case .segmentedControl:     return "segmentedcontrol"
        case .progressIndicator:    return "progressindicator"
        case .activityIndicator:    return "activityindicator"
        default:                    return "other"
        }
    }
}
