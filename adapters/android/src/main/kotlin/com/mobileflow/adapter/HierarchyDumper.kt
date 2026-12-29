package com.mobileflow.adapter

import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.uiautomator.UiDevice
import java.io.ByteArrayOutputStream
import java.time.Instant

class HierarchyDumper(private val device: UiDevice) {

    fun dump(): UiSnapshotData {
        val root = buildTree()
        return UiSnapshotData(
            timestamp = Instant.now().toString(),
            root = root
        )
    }

    fun dumpToXml(): String {
        val outputStream = ByteArrayOutputStream()
        device.dumpWindowHierarchy(outputStream)
        return outputStream.toString("UTF-8")
    }

    private fun buildTree(): UiElementData {
        val rootNode = getRootNode()
        return if (rootNode != null) {
            nodeToElement(rootNode)
        } else {
            UiElementData(
                id = "root",
                text = "Unable to access hierarchy",
                role = "root"
            )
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

    private fun nodeToElement(node: AccessibilityNodeInfo): UiElementData {
        val rect = android.graphics.Rect()
        node.getBoundsInScreen(rect)

        val children = mutableListOf<UiElementData>()
        for (i in 0 until node.childCount) {
            val child = node.getChild(i) ?: continue
            children.add(nodeToElement(child))
            child.recycle()
        }

        return UiElementData(
            id = node.viewIdResourceName,
            text = node.text?.toString(),
            label = node.contentDescription?.toString(),
            role = node.className?.toString(),
            testId = node.viewIdResourceName,
            placeholder = node.hintText?.toString(),
            bounds = BoundsData(rect.left, rect.top, rect.width(), rect.height()),
            enabled = node.isEnabled,
            visible = node.isVisibleToUser,
            children = children
        )
    }
}
