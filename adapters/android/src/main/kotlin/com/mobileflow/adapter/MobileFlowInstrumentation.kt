package com.mobileflow.adapter

import android.os.Bundle
import android.util.Log
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.UiDevice
import org.junit.Test
import org.junit.runner.RunWith
import androidx.test.ext.junit.runners.AndroidJUnit4

@RunWith(AndroidJUnit4::class)
class MobileFlowInstrumentation {

    companion object {
        private const val TAG = "MobileFlow"
        private const val DEFAULT_PORT = 9400
        private const val PORT_ARG = "mobileflow.port"
    }

    @Test
    fun startAdapter() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val args: Bundle = InstrumentationRegistry.getArguments()
        val port = args.getString(PORT_ARG)?.toIntOrNull() ?: DEFAULT_PORT

        Log.i(TAG, "Initializing MobileFlow adapter on port $port")

        val device = UiDevice.getInstance(instrumentation)
        val resolver = ElementResolver(device)
        val hierarchy = HierarchyDumper(device)
        val handler = CommandHandler(device, resolver, hierarchy)
        val server = AdapterServer(handler, port)

        Runtime.getRuntime().addShutdownHook(Thread {
            Log.i(TAG, "Shutting down adapter")
            server.stop()
        })

        Log.i(TAG, "MobileFlow adapter ready")
        server.start()
    }
}
