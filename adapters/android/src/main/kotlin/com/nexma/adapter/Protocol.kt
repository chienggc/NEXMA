package com.nexma.adapter

import com.google.gson.annotations.SerializedName

data class AdapterRequest(
    @SerializedName("protocolVersion") val protocolVersion: String = "1",
    @SerializedName("sessionId") val sessionId: String,
    @SerializedName("requestId") val requestId: String,
    @SerializedName("command") val command: String,
    @SerializedName("payload") val payload: Map<String, Any?> = emptyMap()
)

data class AdapterResponse(
    @SerializedName("protocolVersion") val protocolVersion: String = "1",
    @SerializedName("requestId") val requestId: String,
    @SerializedName("success") val success: Boolean,
    @SerializedName("data") val data: Any? = null,
    @SerializedName("error") val error: ErrorData? = null
) {
    companion object {
        fun ok(requestId: String, data: Any? = null) = AdapterResponse(
            requestId = requestId, success = true, data = data
        )

        fun fail(requestId: String, code: String, message: String) = AdapterResponse(
            requestId = requestId, success = false,
            error = ErrorData(code = code, message = message)
        )
    }
}

data class ErrorData(
    @SerializedName("code") val code: String,
    @SerializedName("message") val message: String
)

data class ElementData(
    @SerializedName("elementId") val elementId: String,
    @SerializedName("text") val text: String? = null,
    @SerializedName("label") val label: String? = null,
    @SerializedName("role") val role: String? = null,
    @SerializedName("testId") val testId: String? = null,
    @SerializedName("placeholder") val placeholder: String? = null,
    @SerializedName("bounds") val bounds: BoundsData? = null,
    @SerializedName("enabled") val enabled: Boolean = true,
    @SerializedName("visible") val visible: Boolean = true,
    @SerializedName("className") val className: String? = null,
    @SerializedName("contentDescription") val contentDescription: String? = null,
    @SerializedName("resourceId") val resourceId: String? = null,
    @SerializedName("checkable") val checkable: Boolean = false,
    @SerializedName("checked") val checked: Boolean = false,
    @SerializedName("scrollable") val scrollable: Boolean = false,
    @SerializedName("focusable") val focusable: Boolean = false,
    @SerializedName("focused") val focused: Boolean = false
)

data class BoundsData(
    @SerializedName("x") val x: Int,
    @SerializedName("y") val y: Int,
    @SerializedName("width") val width: Int,
    @SerializedName("height") val height: Int
)

data class UiSnapshotData(
    @SerializedName("timestamp") val timestamp: String,
    @SerializedName("root") val root: HierarchyNodeData
)

data class HierarchyNodeData(
    @SerializedName("id") val id: String? = null,
    @SerializedName("text") val text: String? = null,
    @SerializedName("label") val label: String? = null,
    @SerializedName("role") val role: String? = null,
    @SerializedName("test_id") val testId: String? = null,
    @SerializedName("placeholder") val placeholder: String? = null,
    @SerializedName("bounds") val bounds: BoundsData? = null,
    @SerializedName("enabled") val enabled: Boolean = true,
    @SerializedName("visible") val visible: Boolean = true,
    @SerializedName("className") val className: String? = null,
    @SerializedName("contentDescription") val contentDescription: String? = null,
    @SerializedName("resourceId") val resourceId: String? = null,
    @SerializedName("checkable") val checkable: Boolean = false,
    @SerializedName("checked") val checked: Boolean = false,
    @SerializedName("scrollable") val scrollable: Boolean = false,
    @SerializedName("focusable") val focusable: Boolean = false,
    @SerializedName("focused") val focused: Boolean = false,
    @SerializedName("children") val children: List<HierarchyNodeData> = emptyList()
)

object ErrorCode {
    const val ELEMENT_NOT_FOUND = "ELEMENT_NOT_FOUND"
    const val AMBIGUOUS_LOCATOR = "AMBIGUOUS_LOCATOR"
    const val TIMEOUT = "TIMEOUT"
    const val SESSION_ERROR = "SESSION_ERROR"
    const val COMMAND_FAILED = "COMMAND_FAILED"
    const val INVALID_REQUEST = "INVALID_REQUEST"
    const val APP_NOT_FOUND = "APP_NOT_FOUND"
    const val STALE_ELEMENT = "STALE_ELEMENT"
    const val ELEMENT_NOT_VISIBLE = "ELEMENT_NOT_VISIBLE"
    const val ELEMENT_NOT_ENABLED = "ELEMENT_NOT_ENABLED"
}
