import XCTest
import MobileFlowAdapter

final class MobileFlowRunnerTests: XCTestCase {

    static let defaultPort: UInt16 = 9400

    private var server: AdapterServer?

    override func setUp() {
        super.setUp()
        continueAfterFailure = true
    }

    override func tearDown() {
        server?.stop()
        server = nil
        super.tearDown()
    }

    func testStartAdapter() throws {
        let app = XCUIApplication()
        app.launch()

        let portString = ProcessInfo.processInfo.environment["MOBILEFLOW_PORT"] ?? "\(Self.defaultPort)"
        let port = UInt16(portString) ?? Self.defaultPort

        let handler = CommandHandler(app: app)
        server = AdapterServer(handler: handler, port: port)
        try server?.start()

        print("[MobileFlow] Adapter running on port \(port). Waiting for commands...")

        let expectation = self.expectation(description: "Keep adapter alive")
        expectation.isInverted = true
        wait(for: [expectation], timeout: 86400)
    }
}
