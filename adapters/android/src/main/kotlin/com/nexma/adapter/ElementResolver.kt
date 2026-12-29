package com.nexma.adapter

import android.graphics.Rect
import android.os.SystemClock
import androidx.test.uiautomator.By
import androidx.test.uiautomator.BySelector
import androidx.test.uiautomator.Direction
import androidx.test.uiautomator.UiDevice
import androidx.test.uiautomator.UiObject2
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap

class ElementResolver(private val device: UiDevice) {

    private val elementCache = ConcurrentHashMap<String, UiObject2>()
    private var cacheGeneration = 0L

    fun resolve(strategy: String, value: String, name: String? = null): List<ElementData> {
        val selector = buildSelector(strategy, value, name)
            ?: throw IllegalArgumentException("Cannot build selector for strategy '$strategy' with value '$value'")
        val objects = device.findObjects(selector)
        return objects.map { obj -> cacheAndConvert(obj) }
    }

    fun resolveUnique(strategy: String, value: String, name: String? = null, strict: Boolean = true): ElementData {
        val elements = resolve(strategy, value, name)
        if (elements.isEmpty()) {
            throw NoSuchElementException("No element found: $strategy='$value'" +
                (if (name != null) " name='$name'" else ""))
        }
        if (strict && elements.size > 1) {
            throw AmbiguousElementException(
                "Multiple elements matched: $strategy='$value' (${elements.size} found). " +
                "Use a more specific locator or set strict=false.",
                elements.size
            )
        }
        return elements[0]
    }

    fun waitForElement(
        strategy: String,
        value: String,
        name: String? = null,
        timeoutMs: Long = 10_000,
        pollMs: Long = 200
    ): ElementData {
        val deadline = SystemClock.elapsedRealtime() + timeoutMs
        var lastError: Exception? = null

        while (SystemClock.elapsedRealtime() < deadline) {
            try {
                val elements = resolve(strategy, value, name)
                val visible = elements.filter { it.visible }
                if (visible.isNotEmpty()) return visible[0]
                if (elements.isNotEmpty()) return elements[0]
            } catch (e: Exception) {
                lastError = e
            }
            SystemClock.sleep(pollMs)
        }
        throw TimeoutException(
            "Element not found within ${timeoutMs}ms: $strategy='$value'" +
            (if (lastError != null) " (last error: ${lastError.message})" else ""),
            timeoutMs
        )
    }

    fun waitAndScrollToElement(
        strategy: String,
        value: String,
        name: String? = null,
        timeoutMs: Long = 10_000,
        maxScrolls: Int = 5,
        direction: Direction = Direction.DOWN
    ): ElementData {
        try {
            return waitForElement(strategy, value, name, timeoutMs = 2000)
        } catch (_: TimeoutException) {}

        val scrollable = device.findObject(By.scrollable(true))
        if (scrollable != null) {
            for (i in 0 until maxScrolls) {
                scrollable.scroll(direction, 0.8f)
                SystemClock.sleep(300)
                try {
                    val elements = resolve(strategy, value, name)
                    val visible = elements.filter { it.visible }
                    if (visible.isNotEmpty()) return visible[0]
                } catch (_: Exception) {}
            }
        }

        return waitForElement(strategy, value, name, timeoutMs = 2000)
    }

    fun isElementVisible(elementId: String): Boolean {
        val obj = elementCache[elementId] ?: return false
        return try {
            val rect = obj.visibleBounds
            rect.width() > 0 && rect.height() > 0
        } catch (_: Exception) {
            false
        }
    }

    fun isElementEnabled(elementId: String): Boolean {
        val obj = elementCache[elementId] ?: return false
        return try { obj.isEnabled } catch (_: Exception) { false }
    }

    fun getElementText(elementId: String): String? {
        val obj = elementCache[elementId]
            ?: throw StaleElementException("Element no longer valid: $elementId")
        return try { obj.text } catch (_: Exception) { null }
    }

    fun getElement(elementId: String): UiObject2? {
        return elementCache[elementId]
    }

    fun invalidateCache() {
        elementCache.clear()
        cacheGeneration++
    }

    private fun buildSelector(strategy: String, value: String, name: String?): BySelector? {
        return when (strategy) {
            "testId", "accessibilityId" -> By.res(value)
            "text" -> By.text(value)
            "textContains" -> By.textContains(value)
            "textStartsWith" -> By.textStartsWith(value)
            "accessibilityLabel", "contentDescription" -> By.desc(value)
            "descContains" -> By.descContains(value)
            "placeholder", "hint" -> By.hint(value)
            "role" -> buildRoleSelector(value, name)
            "className" -> By.clazz(value)
            "resourceId" -> By.res(value)
            else -> null
        }
    }

    private fun buildRoleSelector(role: String, name: String?): BySelector {
        val base = when (role.lowercase()) {
            "button" -> By.clazz("android.widget.Button")
            "imagebutton" -> By.clazz("android.widget.ImageButton")
            "textbox", "textfield", "edittext" -> By.clazz("android.widget.EditText")
            "checkbox" -> By.clazz("android.widget.CheckBox")
            "switch", "toggle" -> By.clazz("android.widget.Switch")
            "radiobutton" -> By.clazz("android.widget.RadioButton")
            "image", "imageview" -> By.clazz("android.widget.ImageView")
            "list", "listview" -> By.clazz("android.widget.ListView")
            "recyclerview" -> By.clazz("androidx.recyclerview.widget.RecyclerView")
            "text", "textview" -> By.clazz("android.widget.TextView")
            "scrollview" -> By.clazz("android.widget.ScrollView")
            "progressbar" -> By.clazz("android.widget.ProgressBar")
            "seekbar", "slider" -> By.clazz("android.widget.SeekBar")
            "spinner", "dropdown" -> By.clazz("android.widget.Spinner")
            "toolbar" -> By.clazz("android.widget.Toolbar")
            "tabhost", "tab" -> By.clazz("android.widget.TabHost")
            "webview" -> By.clazz("android.webkit.WebView")
            else -> By.clazz(role)
        }
        if (name != null) {
            base.desc(name)
        }
        return base
    }

    private fun cacheAndConvert(obj: UiObject2): ElementData {
        val id = UUID.randomUUID().toString()
        elementCache[id] = obj

        val rect: Rect? = try { obj.visibleBounds } catch (_: Exception) { null }
        val fullResourceName = try { obj.resourceName } catch (_: Exception) { null }
        val shortResourceId = fullResourceName?.substringAfter(":id/", fullResourceName)

        return ElementData(
            elementId = id,
            text = try { obj.text } catch (_: Exception) { null },
            label = try { obj.contentDescription } catch (_: Exception) { null },
            role = classNameToRole(try { obj.className } catch (_: Exception) { null }),
            testId = shortResourceId,
            placeholder = try { obj.hint } catch (_: Exception) { null },
            bounds = rect?.let { BoundsData(it.left, it.top, it.width(), it.height()) },
            enabled = try { obj.isEnabled } catch (_: Exception) { true },
            visible = rect != null && rect.width() > 0 && rect.height() > 0,
            className = try { obj.className } catch (_: Exception) { null },
            contentDescription = try { obj.contentDescription } catch (_: Exception) { null },
            resourceId = shortResourceId,
            checkable = try { obj.isCheckable } catch (_: Exception) { false },
            checked = try { obj.isChecked } catch (_: Exception) { false },
            scrollable = try { obj.isScrollable } catch (_: Exception) { false },
            focusable = try { obj.isFocusable } catch (_: Exception) { false },
            focused = try { obj.isFocused } catch (_: Exception) { false }
        )
    }

    companion object {
        fun classNameToRole(className: String?): String? {
            return when (className) {
                "android.widget.Button" -> "button"
                "android.widget.ImageButton" -> "imagebutton"
                "android.widget.EditText" -> "textfield"
                "android.widget.TextView" -> "text"
                "android.widget.CheckBox" -> "checkbox"
                "android.widget.Switch" -> "switch"
                "android.widget.RadioButton" -> "radiobutton"
                "android.widget.ImageView" -> "image"
                "android.widget.ListView" -> "list"
                "android.widget.ScrollView" -> "scrollview"
                "android.widget.ProgressBar" -> "progressbar"
                "android.widget.SeekBar" -> "slider"
                "android.widget.Spinner" -> "dropdown"
                "android.widget.Toolbar" -> "toolbar"
                "android.widget.FrameLayout" -> "container"
                "android.widget.LinearLayout" -> "container"
                "android.widget.RelativeLayout" -> "container"
                "android.view.ViewGroup" -> "group"
                "android.view.View" -> "view"
                "android.webkit.WebView" -> "webview"
                "androidx.recyclerview.widget.RecyclerView" -> "list"
                else -> className?.substringAfterLast(".")?.lowercase()
            }
        }
    }
}

class NoSuchElementException(message: String) : Exception(message)
class AmbiguousElementException(message: String, val count: Int) : Exception(message)
class TimeoutException(message: String, val timeoutMs: Long) : Exception(message)
class StaleElementException(message: String) : Exception(message)
