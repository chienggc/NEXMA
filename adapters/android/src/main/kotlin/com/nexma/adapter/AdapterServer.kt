package com.nexma.adapter

import android.util.Log
import com.google.gson.Gson
import com.google.gson.JsonSyntaxException
import kotlinx.coroutines.*
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.PrintWriter
import java.net.ServerSocket
import java.net.Socket
import java.net.SocketTimeoutException

class AdapterServer(
    private val handler: CommandHandler,
    private val port: Int = 9400
) {
    private val gson = Gson()
    private val tag = "NEXMA"

    @Volatile
    private var running = false
    private var serverSocket: ServerSocket? = null
    private val scope = CoroutineScope(Dispatchers.IO + SupervisorJob())

    fun start() {
        running = true
        serverSocket = ServerSocket(port).apply {
            soTimeout = 2000
        }
        log("Adapter server listening on port $port")

        while (running) {
            try {
                val client = serverSocket?.accept()
                if (client != null) {
                    log("Client connected: ${client.remoteSocketAddress}")
                    handleClientInScope(client)
                }
            } catch (_: SocketTimeoutException) {
                // accept timeout, loop to check running flag
            } catch (e: Exception) {
                if (running) {
                    Log.e(tag, "Accept error: ${e.message}")
                }
            }
        }
    }

    fun stop() {
        running = false
        scope.cancel()
        try { serverSocket?.close() } catch (_: Exception) {}
        log("Adapter server stopped")
    }

    private fun handleClientInScope(socket: Socket) {
        scope.launch {
            handleClient(socket)
        }
    }

    private suspend fun handleClient(socket: Socket) {
        try {
            socket.soTimeout = 60_000
            socket.keepAlive = true
            val reader = BufferedReader(InputStreamReader(socket.getInputStream()))
            val writer = PrintWriter(socket.getOutputStream(), true)

            while (running && !socket.isClosed) {
                val line = withContext(Dispatchers.IO) {
                    try { reader.readLine() } catch (_: SocketTimeoutException) { "" }
                } ?: break

                if (line.isBlank()) continue

                val response = processRequest(line)
                val json = gson.toJson(response)
                withContext(Dispatchers.IO) {
                    writer.println(json)
                    writer.flush()
                }

                if (response.error?.code == "SHUTDOWN") break
            }
        } catch (e: Exception) {
            if (running) {
                Log.e(tag, "Client error: ${e.message}")
            }
        } finally {
            try { socket.close() } catch (_: Exception) {}
            log("Client disconnected")
        }
    }

    private fun processRequest(line: String): AdapterResponse {
        return try {
            val request = gson.fromJson(line, AdapterRequest::class.java)
            if (request.requestId.isNullOrBlank()) {
                return AdapterResponse.fail("unknown", ErrorCode.INVALID_REQUEST, "Missing requestId")
            }
            log("← ${request.command} [${request.requestId}]")
            val startTime = System.currentTimeMillis()

            try {
                val response = handler.handle(request)
                val elapsed = System.currentTimeMillis() - startTime
                log("→ ${if (response.success) "OK" else "FAIL"} [${request.requestId}] ${elapsed}ms")
                response
            } catch (e: ShutdownRequestException) {
                log("Shutdown requested")
                running = false
                AdapterResponse.ok(request.requestId, mapOf("status" to "shutting_down"))
            }
        } catch (e: JsonSyntaxException) {
            Log.e(tag, "Malformed JSON: ${e.message}")
            AdapterResponse.fail("unknown", ErrorCode.INVALID_REQUEST,
                "Malformed JSON: ${e.message}")
        } catch (e: Exception) {
            Log.e(tag, "Process error: ${e.message}")
            AdapterResponse.fail("unknown", ErrorCode.COMMAND_FAILED,
                "Internal error: ${e.message}")
        }
    }

    private fun log(msg: String) {
        Log.i(tag, "[${System.currentTimeMillis()}] $msg")
    }
}
