package com.mobileflow.adapter

import android.graphics.Rect
import androidx.test.uiautomator.By
import androidx.test.uiautomator.BySelector
import androidx.test.uiautomator.UiDevice
import androidx.test.uiautomator.UiObject2
import java.util.UUID

class ElementResolver(private val device: UiDevice) {

    private val elementCache = mutableMapOf<String, UiObject2>()

    fun resolve(strategy: String, value: String, role: String? = null): List<ElementData> {
        val selector = buildSelector(strategy, value, role)
        val objects = device.findObjects(selector)
        return objects.map { obj -> cacheAndConvert(obj) }
    }

    fun getElement(elementId: String): UiObject2? {
        return elementCache[elementId]
    }

    fun clearCache() {
        elementCache.clear()
    }

    private fun buildSelector(strategy: String, value: String, role: String?): BySelector {
        return when (strategy) {
            "testId", "accessibilityId" -> By.res(value)
            "text" -> By.text(value)
            "textContains" -> By.textContains(value)
            "accessibilityLabel" -> By.desc(value)
            "placeholder" -> By.hint(value)
            "role" -> {
                val base = roleToSelector(value)
                if (role != null) base.desc(role) else base
            }
            "xpath" -> By.text(value) // XPath fallback: use text match
            else -> throw IllegalArgumentException("Unknown locator strategy: $strategy")
        }
    }

    private fun roleToSelector(role: String): BySelector {
        return when (role.lowercase()) {
            "button" -> By.clazz("android.widget.Button")
            "textbox", "textfield", "edittext" -> By.clazz("android.widget.EditText")
            "checkbox" -> By.clazz("android.widget.CheckBox")
            "switch", "toggle" -> By.clazz("android.widget.Switch")
            "image", "imageview" -> By.clazz("android.widget.ImageView")
            "list", "listview" -> By.clazz("android.widget.ListView")
            "recyclerview" -> By.clazz("androidx.recyclerview.widget.RecyclerView")
            "text", "textview" -> By.clazz("android.widget.TextView")
            "scrollview" -> By.clazz("android.widget.ScrollView")
            else -> By.clazz(role)
        }
    }

    private fun cacheAndConvert(obj: UiObject2): ElementData {
        val id = UUID.randomUUID().toString()
        elementCache[id] = obj
        val rect: Rect? = try { obj.visibleBounds } catch (_: Exception) { null }
        return ElementData(
            elementId = id,
            text = try { obj.text } catch (_: Exception) { null },
            label = try { obj.contentDescription } catch (_: Exception) { null },
            role = try { obj.className } catch (_: Exception) { null },
            testId = try { obj.resourceName } catch (_: Exception) { null },
            bounds = rect?.let { BoundsData(it.left, it.top, it.width(), it.height()) },
            enabled = try { obj.isEnabled } catch (_: Exception) { true },
            visible = rect != null && rect.width() > 0 && rect.height() > 0
        )
    }
}
