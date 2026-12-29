import Foundation
import Network

public class AdapterServer {

    private let handler: CommandHandler
    private let port: UInt16
    private var listener: NWListener?
    private let queue = DispatchQueue(label: "com.mobileflow.adapter", qos: .userInteractive)
    private let decoder = JSONDecoder()
    private let encoder = JSONEncoder()

    public init(handler: CommandHandler, port: UInt16 = 9400) {
        self.handler = handler
        self.port = port
    }

    public func start() throws {
        let params = NWParameters.tcp
        listener = try NWListener(using: params, on: NWEndpoint.Port(rawValue: port)!)
        listener?.stateUpdateHandler = { state in
            switch state {
            case .ready:
                print("[MobileFlow] Adapter server listening on port \(self.port)")
            case .failed(let error):
                print("[MobileFlow] Server failed: \(error)")
            default:
                break
            }
        }
        listener?.newConnectionHandler = { [weak self] connection in
            self?.handleConnection(connection)
        }
        listener?.start(queue: queue)
    }

    public func stop() {
        listener?.cancel()
        listener = nil
        print("[MobileFlow] Adapter server stopped")
    }

    private func handleConnection(_ connection: NWConnection) {
        connection.stateUpdateHandler = { state in
            switch state {
            case .ready:
                print("[MobileFlow] Client connected")
                self.receive(on: connection)
            case .failed(let error):
                print("[MobileFlow] Connection failed: \(error)")
            default:
                break
            }
        }
        connection.start(queue: queue)
    }

    private func receive(on connection: NWConnection) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: 65536) { [weak self] data, _, isComplete, error in
            guard let self = self else { return }

            if let data = data, !data.isEmpty {
                self.processData(data, on: connection)
            }

            if let error = error {
                print("[MobileFlow] Receive error: \(error)")
                connection.cancel()
                return
            }

            if isComplete {
                connection.cancel()
                return
            }

            self.receive(on: connection)
        }
    }

    private func processData(_ data: Data, on connection: NWConnection) {
        guard let text = String(data: data, encoding: .utf8) else { return }

        for line in text.split(separator: "\n") where !line.isEmpty {
            let lineData = Data(line.utf8)
            let response: AdapterResponse

            do {
                let request = try decoder.decode(AdapterRequest.self, from: lineData)
                print("[MobileFlow] Received: \(request.command) [\(request.requestId)]")
                response = handler.handle(request)
            } catch {
                response = .fail(requestId: "unknown", code: ErrorCode.invalidRequest, message: "Parse error: \(error.localizedDescription)")
            }

            do {
                var json = try encoder.encode(response)
                json.append(contentsOf: "\n".utf8)
                connection.send(content: json, completion: .contentProcessed { error in
                    if let error = error {
                        print("[MobileFlow] Send error: \(error)")
                    }
                })
                print("[MobileFlow] Responded: \(response.success) [\(response.requestId)]")
            } catch {
                print("[MobileFlow] Encode error: \(error)")
            }
        }
    }
}
