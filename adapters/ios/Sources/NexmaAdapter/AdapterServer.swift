import Foundation
import Network
import os.log

public class AdapterServer {

    private let handler: CommandHandler
    private let port: UInt16
    private var listener: NWListener?
    private var activeConnection: NWConnection?
    private let queue = DispatchQueue(label: "com.nexma.adapter", qos: .userInteractive)
    private let decoder = JSONDecoder()
    private let encoder: JSONEncoder = {
        let e = JSONEncoder()
        e.outputFormatting = .sortedKeys
        return e
    }()
    private let log = OSLog(subsystem: "com.nexma.adapter", category: "server")
    private var buffer = Data()
    private var isRunning = false

    public init(handler: CommandHandler, port: UInt16 = 9400) {
        self.handler = handler
        self.port = port
    }

    // MARK: - Lifecycle

    public func start() throws {
        let params = NWParameters.tcp
        params.allowLocalEndpointReuse = true
        guard let nwPort = NWEndpoint.Port(rawValue: port) else {
            throw AdapterServerError.invalidPort(port)
        }
        listener = try NWListener(using: params, on: nwPort)
        isRunning = true

        listener?.stateUpdateHandler = { [weak self] state in
            guard let self = self else { return }
            switch state {
            case .ready:
                os_log("Adapter server listening on port %d", log: self.log, type: .info, self.port)
            case .failed(let error):
                os_log("Server failed: %{public}@", log: self.log, type: .error, error.localizedDescription)
                self.restart()
            case .cancelled:
                os_log("Server cancelled", log: self.log, type: .info)
            default: break
            }
        }

        listener?.newConnectionHandler = { [weak self] connection in
            self?.handleNewConnection(connection)
        }

        listener?.start(queue: queue)
    }

    public func stop() {
        isRunning = false
        activeConnection?.cancel()
        activeConnection = nil
        listener?.cancel()
        listener = nil
        os_log("Adapter server stopped", log: log, type: .info)
    }

    private func restart() {
        guard isRunning else { return }
        os_log("Attempting server restart...", log: log, type: .info)
        listener?.cancel()
        listener = nil
        DispatchQueue.global().asyncAfter(deadline: .now() + 1.0) { [weak self] in
            try? self?.start()
        }
    }

    // MARK: - Connection management

    private func handleNewConnection(_ connection: NWConnection) {
        activeConnection?.cancel()
        activeConnection = connection
        buffer = Data()

        connection.stateUpdateHandler = { [weak self] state in
            guard let self = self else { return }
            switch state {
            case .ready:
                os_log("Client connected", log: self.log, type: .info)
                self.receive(on: connection)
            case .failed(let error):
                os_log("Connection failed: %{public}@", log: self.log, type: .error, error.localizedDescription)
                self.activeConnection = nil
            case .cancelled:
                os_log("Connection closed", log: self.log, type: .info)
                self.activeConnection = nil
            default: break
            }
        }

        connection.start(queue: queue)
    }

    // MARK: - Receive loop

    private func receive(on connection: NWConnection) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: 65536) { [weak self] data, _, isComplete, error in
            guard let self = self else { return }

            if let data = data, !data.isEmpty {
                self.buffer.append(data)
                self.processBuffer(on: connection)
            }

            if let error = error {
                os_log("Receive error: %{public}@", log: self.log, type: .error, error.localizedDescription)
                connection.cancel()
                return
            }

            if isComplete {
                os_log("Connection completed by client", log: self.log, type: .info)
                connection.cancel()
                return
            }

            self.receive(on: connection)
        }
    }

    // MARK: - Process newline-delimited JSON

    private func processBuffer(on connection: NWConnection) {
        while let newlineRange = buffer.range(of: Data("\n".utf8)) {
            let lineData = buffer.subdata(in: buffer.startIndex..<newlineRange.lowerBound)
            buffer.removeSubrange(buffer.startIndex...newlineRange.lowerBound)

            guard !lineData.isEmpty else { continue }

            let response: AdapterResponse
            do {
                let request = try decoder.decode(AdapterRequest.self, from: lineData)
                os_log("→ %{public}@ [%{public}@]", log: log, type: .debug, request.command, request.requestId)

                if request.command == "shutdown" {
                    let shutdownResp = AdapterResponse.ok(requestId: request.requestId,
                                                           data: AnyCodable(["shutdown": true]))
                    sendResponse(shutdownResp, on: connection)
                    DispatchQueue.global().asyncAfter(deadline: .now() + 0.5) { self.stop() }
                    return
                }

                response = handler.handle(request)
            } catch {
                response = .fail(requestId: "unknown", code: ErrorCode.invalidRequest,
                                 message: "Parse error: \(error.localizedDescription)")
            }

            sendResponse(response, on: connection)
        }
    }

    private func sendResponse(_ response: AdapterResponse, on connection: NWConnection) {
        do {
            var json = try encoder.encode(response)
            json.append(contentsOf: "\n".utf8)
            connection.send(content: json, completion: .contentProcessed { [weak self] error in
                if let error = error {
                    os_log("Send error: %{public}@", log: self?.log ?? .default, type: .error,
                           error.localizedDescription)
                }
            })
            os_log("← %{public}@ [%{public}@]", log: log, type: .debug,
                   response.success ? "ok" : "err", response.requestId)
        } catch {
            os_log("Encode error: %{public}@", log: log, type: .error, error.localizedDescription)
        }
    }
}

// MARK: - Errors

public enum AdapterServerError: LocalizedError {
    case invalidPort(UInt16)

    public var errorDescription: String? {
        switch self {
        case .invalidPort(let p): return "Invalid port: \(p)"
        }
    }
}
