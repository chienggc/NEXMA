package com.nexma.adapter

import android.content.Intent
import android.os.RemoteException
import android.os.SystemClock
import android.view.KeyEvent
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.Direction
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
            AdapterResponse.ok(request.requestId, data)
        } catch (e: NoSuchElementException) {
            AdapterResponse.fail(request.requestId, ErrorCode.ELEMENT_NOT_FOUND, e.message ?: "Element not found")
        } catch (e: AmbiguousElementException) {
            AdapterResponse.fail(request.requestId, ErrorCode.AMBIGUOUS_LOCATOR,
                "${e.message} (${e.count} matches)")
        } catch (e: TimeoutException) {
            AdapterResponse.fail(request.requestId, ErrorCode.TIMEOUT,
                "Timed out after ${e.timeoutMs}ms: ${e.message}")
        } catch (e: StaleElementException) {
            AdapterResponse.fail(request.requestId, ErrorCode.STALE_ELEMENT, e.message ?: "Stale element")
        } catch (e: IllegalArgumentException) {
            AdapterResponse.fail(request.requestId, ErrorCode.INVALID_REQUEST, e.message ?: "Invalid request")
        } catch (e: Exception) {
            AdapterResponse.fail(request.requestId, ErrorCode.COMMAND_FAILED,
                "${e.javaClass.simpleName}: ${e.message}")
        }
    }

    private fun dispatch(request: AdapterRequest): Any? {
        return when (request.command) {
            "ping" -> mapOf("status" to "ok", "timestamp" to System.currentTimeMillis())
            "shutdown" -> { throw ShutdownRequestException() }
            "findElement" -> handleFindElement(request.payload)
            "waitForElement" -> handleWaitForElement(request.payload)
            "tap" -> handleTap(request.payload)
            "fill" -> handleFill(request.payload)
            "clearText" -> handleClearText(request.payload)
            "swipe" -> handleSwipe(request.payload)
            "longPress" -> handleLongPress(request.payload)
            "screenshot" -> handleScreenshot()
            "launch" -> handleLaunch(request.payload)
            "terminate" -> handleTerminate(request.payload)
            "getHierarchy" -> handleGetHierarchy(request.payload)
            "isVisible" -> handleIsVisible(request.payload)
            "isEnabled" -> handleIsEnabled(request.payload)
            "getText" -> handleGetText(request.payload)
            "pressBack" -> handlePressBack()
            "pressHome" -> handlePressHome()
            "pressKey" -> handlePressKey(request.payload)
            "setOrientation" -> handleSetOrientation(request.payload)
            "scrollTo" -> handleScrollTo(request.payload)
            else -> throw IllegalArgumentException("Unknown command: ${request.command}")
        }
    }

    private fun handleFindElement(payload: Map<String, Any?>): Any {
        val strategy = requireString(payload, "strategy")
        val value = requireString(payload, "value")
        val name = payload["name"] as? String
        val strict = payload["strict"] as? Boolean ?: true

        resolver.invalidateCache()
        return if (strict) {
            resolver.resolveUnique(strategy, value, name, strict = true)
        } else {
            val elements = resolver.resolve(strategy, value, name)
            if (elements.isEmpty()) {
                throw NoSuchElementException("No element found: $strategy='$value'")
            }
            elements
        }
    }

    private fun handleWaitForElement(payload: Map<String, Any?>): Any {
        val strategy = requireString(payload, "strategy")
        val value = requireString(payload, "value")
        val name = payload["name"] as? String
        val timeoutMs = (payload["timeout"] as? Number)?.toLong() ?: 10_000
        val scroll = payload["scroll"] as? Boolean ?: false

        resolver.invalidateCache()
        return if (scroll) {
            val dirStr = (payload["scrollDirection"] as? String) ?: "down"
            val maxScrolls = (payload["maxScrolls"] as? Number)?.toInt() ?: 5
            val direction = parseDirection(dirStr)
            resolver.waitAndScrollToElement(strategy, value, name, timeoutMs, maxScrolls, direction)
        } else {
            resolver.waitForElement(strategy, value, name, timeoutMs)
        }
    }

    private fun handleTap(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
        if (elementId != null) {
            val obj = resolver.getElement(elementId)
                ?: throw StaleElementException("Element no longer valid: $elementId")
            if (!obj.isEnabled) throw IllegalStateException("Element is not enabled")
            obj.click()
            resolver.invalidateCache()
            return null
        }
        val x = (payload["x"] as? Number)?.toInt()
        val y = (payload["y"] as? Number)?.toInt()
        if (x != null && y != null) {
            device.click(x, y)
            resolver.invalidateCache()
            return null
        }
        throw IllegalArgumentException("tap requires 'elementId' or 'x'/'y' coordinates")
    }

    private fun handleFill(payload: Map<String, Any?>): Any? {
        val elementId = requireString(payload, "elementId")
        val text = requireString(payload, "text")
        val clear = payload["clear"] as? Boolean ?: true

        val obj = resolver.getElement(elementId)
            ?: throw StaleElementException("Element no longer valid: $elementId")
        obj.click()
        if (clear) obj.clear()
        obj.setText(text)
        resolver.invalidateCache()
        return null
    }

    private fun handleClearText(payload: Map<String, Any?>): Any? {
        val elementId = requireString(payload, "elementId")
        val obj = resolver.getElement(elementId)
            ?: throw StaleElementException("Element no longer valid: $elementId")
        obj.click()
        obj.clear()
        resolver.invalidateCache()
        return null
    }

    private fun handleSwipe(payload: Map<String, Any?>): Any? {
        val startX = (payload["startX"] as? Number)?.toInt()
        val startY = (payload["startY"] as? Number)?.toInt()
        val endX = (payload["endX"] as? Number)?.toInt()
        val endY = (payload["endY"] as? Number)?.toInt()
        val durationMs = (payload["durationMs"] as? Number)?.toInt() ?: 300

        if (startX != null && startY != null && endX != null && endY != null) {
            val steps = (durationMs / 5).coerceAtLeast(1)
            device.swipe(startX, startY, endX, endY, steps)
            resolver.invalidateCache()
            return null
        }

        val direction = payload["direction"] as? String
        if (direction != null) {
            val w = device.displayWidth
            val h = device.displayHeight
            val centerX = w / 2
            val centerY = h / 2
            val dist = (h * 0.4).toInt()
            val steps = (durationMs / 5).coerceAtLeast(1)
            when (direction.lowercase()) {
                "up" -> device.swipe(centerX, centerY + dist, centerX, centerY - dist, steps)
                "down" -> device.swipe(centerX, centerY - dist, centerX, centerY + dist, steps)
                "left" -> device.swipe(centerX + dist, centerY, centerX - dist, centerY, steps)
                "right" -> device.swipe(centerX - dist, centerY, centerX + dist, centerY, steps)
                else -> throw IllegalArgumentException("Invalid direction: $direction")
            }
            resolver.invalidateCache()
            return null
        }

        throw IllegalArgumentException("swipe requires 'startX/startY/endX/endY' or 'direction'")
    }

    private fun handleLongPress(payload: Map<String, Any?>): Any? {
        val elementId = payload["elementId"] as? String
        if (elementId != null) {
            val obj = resolver.getElement(elementId)
                ?: throw StaleElementException("Element no longer valid: $elementId")
            obj.longClick()
            resolver.invalidateCache()
            return null
        }
        val x = (payload["x"] as? Number)?.toInt()
        val y = (payload["y"] as? Number)?.toInt()
        val durationMs = (payload["durationMs"] as? Number)?.toInt() ?: 1500
        if (x != null && y != null) {
            device.swipe(x, y, x, y, durationMs / 5)
            resolver.invalidateCache()
            return null
        }
        throw IllegalArgumentException("longPress requires 'elementId' or 'x'/'y' coordinates")
    }

    private fun handleScreenshot(): Any {
        val file = File.createTempFile("nexma_screenshot", ".png")
        try {
            device.takeScreenshot(file)
            val bytes = file.readBytes()
            return mapOf("data" to Base64.getEncoder().encodeToString(bytes), "format" to "png")
        } finally {
            file.delete()
        }
    }

    private fun handleLaunch(payload: Map<String, Any?>): Any? {
        val appId = requireString(payload, "appId")
        val context = InstrumentationRegistry.getInstrumentation().context
        val intent = context.packageManager.getLaunchIntentForPackage(appId)
            ?: throw IllegalArgumentException("App not found: $appId")
        intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK or Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)

        val waitMs = (payload["waitMs"] as? Number)?.toLong() ?: 2000
        SystemClock.sleep(waitMs)
        resolver.invalidateCache()
        return null
    }

    private fun handleTerminate(payload: Map<String, Any?>): Any? {
        val appId = requireString(payload, "appId")
        device.executeShellCommand("am force-stop $appId")
        resolver.invalidateCache()
        return null
    }

    private fun handleGetHierarchy(payload: Map<String, Any?>): Any {
        val maxDepth = (payload["maxDepth"] as? Number)?.toInt() ?: 30
        val skipSystem = payload["skipSystemUi"] as? Boolean ?: true
        val subtreeOf = payload["rootElementId"] as? String

        return if (subtreeOf != null) {
            hierarchy.dumpSubtree(subtreeOf, resolver, maxDepth)
                ?: throw NoSuchElementException("Element not found for subtree dump: $subtreeOf")
        } else {
            hierarchy.dump(maxDepth, skipSystem)
        }
    }

    private fun handleIsVisible(payload: Map<String, Any?>): Any {
        val elementId = requireString(payload, "elementId")
        return mapOf("visible" to resolver.isElementVisible(elementId))
    }

    private fun handleIsEnabled(payload: Map<String, Any?>): Any {
        val elementId = requireString(payload, "elementId")
        return mapOf("enabled" to resolver.isElementEnabled(elementId))
    }

    private fun handleGetText(payload: Map<String, Any?>): Any {
        val elementId = requireString(payload, "elementId")
        val text = resolver.getElementText(elementId)
        return mapOf("text" to text)
    }

    private fun handlePressBack(): Any? {
        device.pressBack()
        resolver.invalidateCache()
        return null
    }

    private fun handlePressHome(): Any? {
        device.pressHome()
        resolver.invalidateCache()
        return null
    }

    private fun handlePressKey(payload: Map<String, Any?>): Any? {
        val keyName = payload["key"] as? String
        if (keyName != null) {
            val keyCode = when (keyName.lowercase()) {
                "back" -> KeyEvent.KEYCODE_BACK
                "home" -> KeyEvent.KEYCODE_HOME
                "menu" -> KeyEvent.KEYCODE_MENU
                "enter" -> KeyEvent.KEYCODE_ENTER
                "tab" -> KeyEvent.KEYCODE_TAB
                "delete", "backspace" -> KeyEvent.KEYCODE_DEL
                "search" -> KeyEvent.KEYCODE_SEARCH
                "volumeup" -> KeyEvent.KEYCODE_VOLUME_UP
                "volumedown" -> KeyEvent.KEYCODE_VOLUME_DOWN
                else -> throw IllegalArgumentException("Unknown key name: $keyName")
            }
            device.pressKeyCode(keyCode)
            return null
        }
        val keyCode = (payload["keyCode"] as? Number)?.toInt()
            ?: throw IllegalArgumentException("pressKey requires 'key' name or 'keyCode' int")
        device.pressKeyCode(keyCode)
        return null
    }

    private fun handleSetOrientation(payload: Map<String, Any?>): Any? {
        val orientation = requireString(payload, "orientation")
        try {
            when (orientation.lowercase()) {
                "natural", "portrait" -> device.setOrientationNatural()
                "left" -> device.setOrientationLeft()
                "right" -> device.setOrientationRight()
                else -> throw IllegalArgumentException("Unknown orientation: $orientation (use natural/portrait/left/right)")
            }
        } catch (e: RemoteException) {
            throw IllegalStateException("Failed to set orientation: ${e.message}")
        }
        resolver.invalidateCache()
        return null
    }

    private fun handleScrollTo(payload: Map<String, Any?>): Any {
        val strategy = requireString(payload, "strategy")
        val value = requireString(payload, "value")
        val name = payload["name"] as? String
        val timeoutMs = (payload["timeout"] as? Number)?.toLong() ?: 10_000
        val maxScrolls = (payload["maxScrolls"] as? Number)?.toInt() ?: 5
        val dirStr = (payload["direction"] as? String) ?: "down"

        resolver.invalidateCache()
        return resolver.waitAndScrollToElement(
            strategy, value, name, timeoutMs, maxScrolls, parseDirection(dirStr)
        )
    }

    private fun parseDirection(dir: String): Direction {
        return when (dir.lowercase()) {
            "up" -> Direction.UP
            "down" -> Direction.DOWN
            "left" -> Direction.LEFT
            "right" -> Direction.RIGHT
            else -> Direction.DOWN
        }
    }

    private fun requireString(payload: Map<String, Any?>, key: String): String {
        return payload[key] as? String
            ?: throw IllegalArgumentException("Missing required field: '$key'")
    }
}

class ShutdownRequestException : Exception("Shutdown requested")
