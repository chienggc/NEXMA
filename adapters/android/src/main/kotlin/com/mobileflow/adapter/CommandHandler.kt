package com.mobileflow.adapter

import android.content.Context
import android.content.Intent
import android.os.SystemClock
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.UiDevice
import java.io.File
import java.util.Base64

class CommandHandler(
    private val device: UiDevice,
    private val resolver: ElementResolver,
    private val hierarchy: HierarchyDumper
) {

    fun handle(request: AdapterRequest): AdapterResponse {
        return try {
            val data = dispatch(request)
            AdapterResponse(
                requestId = request.requestId,
                success = true,
                data = data
            )
        } catch (e: Exception) {
            AdapterResponse(
                requestId = request.requestId,
                success = false,
                error = ErrorData(
                    code = errorCodeFor(e),
                    message = e.message ?: "Unknown error"
                )
            )
        }
    }

    private fun dispatch(request: AdapterRequest): Any? {
        return when (request.command) {
            "findElement" -> handleFindElement(request.payload)
            "tap" -> handleTap(request.payload)
            "fill" -> handleFill(request.payload)
            "swipe" -> handleSwipe(request.payload)
            "screenshot" -> handleScreenshot()
            "launch" -> handleLaunch(request.payload)
            "terminate" -> handleTerminate(request.payload)
            "getHierarchy" -> handleGetHierarchy()
            "clearText" -> handleClearText(request.payload)
            "longPress" -> handleLongPress(request.payload)
            "pressKey" -> handlePressKey(request.payload)
            else -> throw IllegalArgumentException("Unknown command: ${request.command}")
        }
    }

    private fun handleFindElement(payload: Map<String, Any?>): Any {
        val strategy = payload["strategy"] as? String
            ?: throw IllegalArgumentException("Missing 'strategy'")
        val value = payload["value"] as? String
            ?: throw IllegalArgumentException("Missing 'value'")
        val name = payload["name"] as? String

        val elements = resolver.resolve(strategy, value, name)
        if (elements.isEmpty()) {
            throw NoSuchElementException("No element found: $strategy='$value'")
        }
        if (elements.size > 1 && payload["strict"] == true) {
            throw AmbiguousElementException(
                "Multiple elements found: $strategy='$value' (${elements.size} matches)",
                elements.size
            )
        }
        return if (elements.size == 1) elements[0] else elements
    }

    private fun handleTap(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
        if (elementId != null) {
            val obj = resolver.getElement(elementId)
                ?: throw NoSuchElementException("Stale element: $elementId")
            obj.click()
            return null
        }
        val x = (payload["x"] as? Number)?.toInt()
        val y = (payload["y"] as? Number)?.toInt()
        if (x != null && y != null) {
            device.click(x, y)
            return null
        }
        throw IllegalArgumentException("tap requires 'elementId' or 'x'/'y'")
    }

    private fun handleFill(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
            ?: throw IllegalArgumentException("Missing 'elementId'")
        val text = payload["text"] as? String
            ?: throw IllegalArgumentException("Missing 'text'")

        val obj = resolver.getElement(elementId)
            ?: throw NoSuchElementException("Stale element: $elementId")
        obj.click()
        obj.clear()
        obj.setText(text)
        return null
    }

    private fun handleClearText(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
            ?: throw IllegalArgumentException("Missing 'elementId'")
        val obj = resolver.getElement(elementId)
            ?: throw NoSuchElementException("Stale element: $elementId")
        obj.clear()
        return null
    }

    private fun handleSwipe(payload: Map<String, Any?>): Any? {
        val startX = (payload["startX"] as? Number)?.toInt() ?: 0
        val startY = (payload["startY"] as? Number)?.toInt() ?: 0
        val endX = (payload["endX"] as? Number)?.toInt() ?: 0
        val endY = (payload["endY"] as? Number)?.toInt() ?: 0
        val durationMs = (payload["durationMs"] as? Number)?.toInt() ?: 300
        val steps = durationMs / 5
        device.swipe(startX, startY, endX, endY, steps.coerceAtLeast(1))
        return null
    }

    private fun handleLongPress(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
        if (elementId != null) {
            val obj = resolver.getElement(elementId)
                ?: throw NoSuchElementException("Stale element: $elementId")
            obj.longClick()
            return null
        }
        val x = (payload["x"] as? Number)?.toInt()
        val y = (payload["y"] as? Number)?.toInt()
        if (x != null && y != null) {
            device.swipe(x, y, x, y, 200)
            return null
        }
        throw IllegalArgumentException("longPress requires 'elementId' or 'x'/'y'")
    }

    private fun handlePressKey(payload: Map<String, Any?>): Any? {
        val keyCode = (payload["keyCode"] as? Number)?.toInt()
            ?: throw IllegalArgumentException("Missing 'keyCode'")
        device.pressKeyCode(keyCode)
        return null
    }

    private fun handleScreenshot(): Any {
        val file = File.createTempFile("mobileflow_screenshot", ".png")
        device.takeScreenshot(file)
        val bytes = file.readBytes()
        file.delete()
        return mapOf("data" to Base64.getEncoder().encodeToString(bytes), "format" to "png")
    }

    private fun handleLaunch(payload: Map<String, Any?>): Any? {
        val appId = payload["appId"] as? String
            ?: throw IllegalArgumentException("Missing 'appId'")
        val context = InstrumentationRegistry.getInstrumentation().context
        val intent = context.packageManager.getLaunchIntentForPackage(appId)
            ?: throw IllegalArgumentException("App not found: $appId")
        intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK or Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)
        SystemClock.sleep(1000)
        resolver.clearCache()
        return null
    }

    private fun handleTerminate(payload: Map<String, Any?>): Any? {
        val appId = payload["appId"] as? String
            ?: throw IllegalArgumentException("Missing 'appId'")
        device.executeShellCommand("am force-stop $appId")
        resolver.clearCache()
        return null
    }

    private fun handleGetHierarchy(): Any {
        return hierarchy.dump()
    }

    private fun errorCodeFor(e: Exception): String {
        return when (e) {
            is NoSuchElementException -> ErrorCode.ELEMENT_NOT_FOUND
            is AmbiguousElementException -> ErrorCode.AMBIGUOUS_LOCATOR
            is IllegalArgumentException -> ErrorCode.INVALID_REQUEST
            else -> ErrorCode.COMMAND_FAILED
        }
    }
}

class NoSuchElementException(message: String) : Exception(message)
class AmbiguousElementException(message: String, val count: Int) : Exception(message)
