package com.nexma.adapter

import android.os.SystemClock
import androidx.test.uiautomator.Direction
import androidx.test.uiautomator.UiDevice

class DeviceActions(
    private val device: UiDevice,
    private val resolver: ElementResolver
) {

    fun scrollToElement(
        strategy: String,
        value: String,
        name: String? = null,
        maxScrolls: Int = 5,
        direction: Direction = Direction.DOWN,
        timeoutMs: Long = 10_000
    ): ElementData {
        return resolver.waitAndScrollToElement(strategy, value, name, timeoutMs, maxScrolls, direction)
    }

    fun waitForScreen(
        indicatorStrategy: String,
        indicatorValue: String,
        timeoutMs: Long = 10_000
    ): Boolean {
        return try {
            resolver.waitForElement(indicatorStrategy, indicatorValue, timeoutMs = timeoutMs)
            true
        } catch (_: TimeoutException) {
            false
        }
    }

    fun clearAndFill(elementId: String, text: String) {
        val obj = resolver.getElement(elementId)
            ?: throw StaleElementException("Element no longer valid: $elementId")
        obj.click()
        SystemClock.sleep(100)
        obj.clear()
        SystemClock.sleep(100)
        obj.setText(text)
    }

    fun tapAndWait(
        elementId: String,
        waitStrategy: String,
        waitValue: String,
        timeoutMs: Long = 10_000
    ): ElementData {
        val obj = resolver.getElement(elementId)
            ?: throw StaleElementException("Element no longer valid: $elementId")
        obj.click()
        resolver.invalidateCache()
        return resolver.waitForElement(waitStrategy, waitValue, timeoutMs = timeoutMs)
    }

    fun dismissKeyboard() {
        try {
            device.pressBack()
            SystemClock.sleep(300)
        } catch (_: Exception) {}
    }

    fun waitForIdle(timeoutMs: Long = 5_000) {
        device.waitForIdle(timeoutMs)
    }

    fun scrollDown(percent: Float = 0.8f): Boolean {
        val scrollable = device.findObject(androidx.test.uiautomator.By.scrollable(true))
        return scrollable?.scroll(Direction.DOWN, percent) ?: false
    }

    fun scrollUp(percent: Float = 0.8f): Boolean {
        val scrollable = device.findObject(androidx.test.uiautomator.By.scrollable(true))
        return scrollable?.scroll(Direction.UP, percent) ?: false
    }
}
