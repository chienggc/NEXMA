package com.mobileflow.adapter

import android.util.Log
import com.google.gson.Gson
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.PrintWriter
import java.net.ServerSocket
import java.net.Socket

class AdapterServer(
    private val handler: CommandHandler,
    private val port: Int = 9400
) {
    private val gson = Gson()
    private val tag = "MobileFlow"

    @Volatile
    private var running = false
    private var serverSocket: ServerSocket? = null

    fun start() {
        running = true
        serverSocket = ServerSocket(port)
        Log.i(tag, "Adapter server listening on port $port")

        while (running) {
            try {
                val client = serverSocket?.accept() ?: break
                handleClient(client)
            } catch (e: Exception) {
                if (running) {
                    Log.e(tag, "Accept error: ${e.message}")
                }
            }
        }
    }

    fun stop() {
        running = false
        try { serverSocket?.close() } catch (_: Exception) {}
        Log.i(tag, "Adapter server stopped")
    }

    private fun handleClient(socket: Socket) {
        try {
            socket.soTimeout = 30_000
            val reader = BufferedReader(InputStreamReader(socket.getInputStream()))
            val writer = PrintWriter(socket.getOutputStream(), true)

            while (running) {
                val line = reader.readLine() ?: break
                if (line.isBlank()) continue

                val response = try {
                    val request = gson.fromJson(line, AdapterRequest::class.java)
                    Log.d(tag, "Received: ${request.command} [${request.requestId}]")
                    handler.handle(request)
                } catch (e: Exception) {
                    AdapterResponse(
                        requestId = "unknown",
                        success = false,
                        error = ErrorData(
                            code = ErrorCode.INVALID_REQUEST,
                            message = "Failed to parse request: ${e.message}"
                        )
                    )
                }

                val json = gson.toJson(response)
                writer.println(json)
                Log.d(tag, "Responded: ${response.success} [${response.requestId}]")
            }
        } catch (e: Exception) {
            Log.e(tag, "Client error: ${e.message}")
        } finally {
            try { socket.close() } catch (_: Exception) {}
        }
    }
}
