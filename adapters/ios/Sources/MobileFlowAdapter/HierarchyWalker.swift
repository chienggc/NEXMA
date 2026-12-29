import Foundation
import XCTest

public class HierarchyWalker {

    private let app: XCUIApplication

    public init(app: XCUIApplication) {
        self.app = app
    }

    public func dump() -> UiSnapshotData {
        let formatter = ISO8601DateFormatter()
        let root = walkElement(app)
        return UiSnapshotData(
            timestamp: formatter.string(from: Date()),
            root: root
        )
    }

    private func walkElement(_ element: XCUIElement) -> UiElementData {
        let frame = element.frame
        let bounds = BoundsData(
            x: Int(frame.origin.x),
            y: Int(frame.origin.y),
            width: Int(frame.size.width),
            height: Int(frame.size.height)
        )

        var children: [UiElementData] = []
        let childCount = element.children(matching: .any).count
        for i in 0..<childCount {
            let child = element.children(matching: .any).element(boundBy: i)
            if child.exists {
                children.append(walkElement(child))
            }
        }

        return UiElementData(
            id: element.identifier.isEmpty ? nil : element.identifier,
            text: element.value as? String,
            label: element.label.isEmpty ? nil : element.label,
            role: String(describing: element.elementType),
            testId: element.identifier.isEmpty ? nil : element.identifier,
            placeholder: element.placeholderValue,
            bounds: bounds,
            enabled: element.isEnabled,
            visible: element.exists && frame.width > 0 && frame.height > 0,
            children: children
        )
    }
}
