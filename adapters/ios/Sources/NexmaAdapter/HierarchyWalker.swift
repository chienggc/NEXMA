import Foundation
import XCTest

public class HierarchyWalker {

    private let app: XCUIApplication

    public init(app: XCUIApplication) {
        self.app = app
    }

    // MARK: - Full dump

    public func dump(maxDepth: Int = 20, includeSystemElements: Bool = false) -> UiSnapshotData {
        let formatter = ISO8601DateFormatter()
        let root = walkElement(app, depth: 0, maxDepth: maxDepth,
                               includeSystemElements: includeSystemElements)
        return UiSnapshotData(timestamp: formatter.string(from: Date()), root: root)
    }

    // MARK: - Focused subtree

    public func dumpSubtree(rootElement: XCUIElement, maxDepth: Int = 10) -> UiElementNode {
        return walkElement(rootElement, depth: 0, maxDepth: maxDepth, includeSystemElements: false)
    }

    // MARK: - Walk

    private func walkElement(_ element: XCUIElement, depth: Int, maxDepth: Int,
                             includeSystemElements: Bool) -> UiElementNode {
        let frame = element.frame
        let isVisible = element.exists && frame.width > 0 && frame.height > 0

        var children: [UiElementNode] = []
        if depth < maxDepth {
            let childQuery = element.children(matching: .any)
            let childCount = childQuery.count
            for i in 0..<childCount {
                let child = childQuery.element(boundBy: i)
                guard child.exists else { continue }

                if !includeSystemElements && isSystemElement(child) { continue }

                children.append(
                    walkElement(child, depth: depth + 1, maxDepth: maxDepth,
                                includeSystemElements: includeSystemElements)
                )
            }
        }

        return UiElementNode(
            id: element.identifier.isEmpty ? nil : element.identifier,
            text: element.value as? String,
            label: element.label.isEmpty ? nil : element.label,
            role: elementTypeToRole(element.elementType),
            testId: element.identifier.isEmpty ? nil : element.identifier,
            placeholder: element.placeholderValue,
            value: stringValue(of: element),
            bounds: BoundsData(frame: frame),
            enabled: element.isEnabled,
            visible: isVisible,
            isHittable: element.isHittable,
            children: children
        )
    }

    // MARK: - Helpers

    private func isSystemElement(_ element: XCUIElement) -> Bool {
        let systemIdentifiers = ["StatusBarView", "SpringBoard"]
        if systemIdentifiers.contains(where: { element.identifier.contains($0) }) { return true }
        if element.elementType == .statusBar { return true }
        if element.elementType == .keyboard { return true }
        return false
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
        case .window:               return "window"
        case .application:          return "application"
        case .other:                return "other"
        default:                    return "other"
        }
    }
}
