import XCTest
import NEXMAAdapter

final class NEXMARunnerTests: XCTestCase {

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
        let bundleId = ProcessInfo.processInfo.environment["NEXMA_APP_BUNDLE_ID"]
            ?? ProcessInfo.processInfo.environment["NEXMA_APP_BUNDLE_ID"]
            ?? ""
        let portString = ProcessInfo.processInfo.environment["NEXMA_PORT"]
            ?? ProcessInfo.processInfo.environment["NEXMA_PORT"]
            ?? "\(Self.defaultPort)"
        let port = UInt16(portString) ?? Self.defaultPort

        let app: XCUIApplication
        if bundleId.isEmpty {
            app = XCUIApplication()
        } else {
            app = XCUIApplication(bundleIdentifier: bundleId)
        }

        XCTContext.runActivity(named: "Launch target application") { _ in
            app.launch()
            XCTAssertTrue(app.wait(for: .runningForeground, timeout: 15),
                          "App did not reach foreground state")
        }

        let handler = CommandHandler(app: app)
        server = AdapterServer(handler: handler, port: port)

        XCTContext.runActivity(named: "Start adapter server on port \(port)") { _ in
            do {
                try server?.start()
            } catch {
                XCTFail("Failed to start adapter: \(error)")
            }
        }

        print("[NEXMA] Adapter running on port \(port). Waiting for commands...")

        let keepAlive = expectation(description: "Keep adapter alive")
        keepAlive.isInverted = true
        wait(for: [keepAlive], timeout: 86400)
    }
}
