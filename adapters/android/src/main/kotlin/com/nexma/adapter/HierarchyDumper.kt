package com.nexma.adapter

import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.uiautomator.UiDevice
import java.io.ByteArrayOutputStream
import java.time.Instant

class HierarchyDumper(private val device: UiDevice) {

    companion object {
        private const val MAX_DEPTH = 30
        private val SYSTEM_PACKAGES = setOf(
            "com.android.systemui",
            "com.android.launcher",
            "com.android.launcher3"
        )
    }

    fun dump(maxDepth: Int = MAX_DEPTH, skipSystemUi: Boolean = true): UiSnapshotData {
        val root = buildTree(maxDepth, skipSystemUi)
        return UiSnapshotData(
            timestamp = Instant.now().toString(),
            root = root
        )
    }

    fun dumpSubtree(rootElementId: String, resolver: ElementResolver, maxDepth: Int = MAX_DEPTH): HierarchyNodeData? {
        val obj = resolver.getElement(rootElementId) ?: return null
        return try {
            val node = extractAccessibilityNode(obj)
            if (node != null) nodeToElement(node, 0, maxDepth) else null
        } catch (_: Exception) {
            null
        }
    }

    fun dumpToXml(): String {
        val outputStream = ByteArrayOutputStream()
        device.dumpWindowHierarchy(outputStream)
        return outputStream.toString("UTF-8")
    }

    private fun buildTree(maxDepth: Int, skipSystemUi: Boolean): HierarchyNodeData {
        val windows = getActiveWindows()
        if (windows.isEmpty()) {
            val rootNode = getRootNode()
            return if (rootNode != null) {
                val result = nodeToElement(rootNode, 0, maxDepth)
                rootNode.recycle()
                result
            } else {
                HierarchyNodeData(id = "root", role = "root", text = "Unable to access hierarchy")
            }
        }

        val children = mutableListOf<HierarchyNodeData>()
        for (window in windows) {
            val root = window.root ?: continue
            val packageName = root.packageName?.toString()
            if (skipSystemUi && packageName != null && packageName in SYSTEM_PACKAGES) {
                root.recycle()
                continue
            }
            children.add(nodeToElement(root, 0, maxDepth))
            root.recycle()
        }

        return HierarchyNodeData(
            id = "root",
            role = "root",
            children = children,
            visible = true,
            enabled = true
        )
    }

    private fun getActiveWindows(): List<AccessibilityNodeInfo> {
        return try {
            val service = device.javaClass.getDeclaredMethod("getUiAutomation")
            service.isAccessible = true
            val automation = service.invoke(device)
            val windowsMethod = automation.javaClass.getDeclaredMethod("getWindows")
            @Suppress("UNCHECKED_CAST")
            val windows = windowsMethod.invoke(automation) as? List<*>
            windows?.mapNotNull { w ->
                try {
                    val rootMethod = w!!.javaClass.getDeclaredMethod("getRoot")
                    rootMethod.invoke(w) as? AccessibilityNodeInfo
                } catch (_: Exception) { null }
            } ?: emptyList()
        } catch (_: Exception) {
            emptyList()
        }
    }

    private fun getRootNode(): AccessibilityNodeInfo? {
        return try {
            val field = device.javaClass.getDeclaredMethod("getQueryController")
            field.isAccessible = true
            val controller = field.invoke(device)
            val rootMethod = controller.javaClass.getDeclaredMethod("getRootNode")
            rootMethod.isAccessible = true
            rootMethod.invoke(controller) as? AccessibilityNodeInfo
        } catch (_: Exception) {
            null
        }
    }

    private fun extractAccessibilityNode(obj: Any): AccessibilityNodeInfo? {
        return try {
            val field = obj.javaClass.getDeclaredField("mCachedNode")
            field.isAccessible = true
            field.get(obj) as? AccessibilityNodeInfo
        } catch (_: Exception) {
            null
        }
    }

    private fun nodeToElement(node: AccessibilityNodeInfo, depth: Int, maxDepth: Int): HierarchyNodeData {
        val rect = android.graphics.Rect()
        node.getBoundsInScreen(rect)

        val fullResourceId = node.viewIdResourceName
        val shortResourceId = fullResourceId?.let {
            if (it.contains(":id/")) it.substringAfter(":id/") else it
        }

        val className = node.className?.toString()

        val children = mutableListOf<HierarchyNodeData>()
        if (depth < maxDepth) {
            for (i in 0 until node.childCount) {
                val child = node.getChild(i) ?: continue
                children.add(nodeToElement(child, depth + 1, maxDepth))
                child.recycle()
            }
        }

        return HierarchyNodeData(
            id = fullResourceId,
            text = node.text?.toString(),
            label = node.contentDescription?.toString(),
            role = ElementResolver.classNameToRole(className),
            testId = shortResourceId,
            placeholder = node.hintText?.toString(),
            bounds = BoundsData(rect.left, rect.top, rect.width(), rect.height()),
            enabled = node.isEnabled,
            visible = node.isVisibleToUser,
            className = className,
            contentDescription = node.contentDescription?.toString(),
            resourceId = shortResourceId,
            checkable = node.isCheckable,
            checked = node.isChecked,
            scrollable = node.isScrollable,
            focusable = node.isFocusable,
            focused = node.isFocused,
            children = children
        )
    }
}
