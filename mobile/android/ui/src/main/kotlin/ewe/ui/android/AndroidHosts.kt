package ewe.ui.android

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import android.view.View
import ewe.ui.NativeCommandId
import ewe.ui.runtime.*

/** Delivers system notifications to the Android notification shade. */
object AndroidDeviceNotifier {
    const val CHANNEL_ID: String = "ewe_notifications"
    private const val CHANNEL_NAME: String = "App Notifications"

    private val deliveredKeys = mutableSetOf<String>()

    /** Optional hook used by unit and Compose tests to capture posted notifications. */
    @Volatile
    internal var testSink: ((key: String, title: String, body: String) -> Unit)? = null

    internal fun resetForTest() {
        synchronized(deliveredKeys) { deliveredKeys.clear() }
    }

    /** Post one system notification once per unique delivery key. */
    fun post(context: Context, key: String, title: String, body: String): Boolean {
        val cleanTitle = title.trim().ifEmpty { "Notification" }
        val cleanBody = body.trim()
        synchronized(deliveredKeys) {
            if (!deliveredKeys.add(key)) return false
        }
        testSink?.let { sink ->
            sink(key, cleanTitle, cleanBody)
            return true
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            return false
        }
        val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
            ?: return false
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                CHANNEL_NAME,
                NotificationManager.IMPORTANCE_HIGH,
            )
            manager.createNotificationChannel(channel)
        }
        val smallIcon = context.applicationInfo.icon.takeIf { it != 0 }
            ?: android.R.drawable.ic_dialog_info
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(context, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(context)
        }
        builder
            .setSmallIcon(smallIcon)
            .setContentTitle(cleanTitle)
            .setContentText(cleanBody)
            .setStyle(Notification.BigTextStyle().bigText(cleanBody))
            .setAutoCancel(true)
        context.packageManager.getLaunchIntentForPackage(context.packageName)?.let { launchIntent ->
            launchIntent.addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            builder.setContentIntent(PendingIntent.getActivity(context, key.hashCode(), launchIntent, flags))
        }
        manager.notify(key.hashCode(), builder.build())
        return true
    }
}

class MainGapTimer(private val handler: Handler = Handler(Looper.getMainLooper())) : GapTimer {
    override fun schedule(delayMs: Long, callback: () -> Unit): Cancel {
        val task = Runnable(callback)
        handler.postDelayed(task, delayMs)
        return Cancel { handler.removeCallbacks(task) }
    }
}

class SystemCommandHost(private val view: View) : CommandHost {
    override fun run(command: UShort, args: Map<String, Property>): Boolean {
        val context = view.context
        return when (command) {
            NativeCommandId.HAPTIC ->
                view.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
            NativeCommandId.OPEN_URL -> {
                val url = args["url"]?.label ?: return false
                val uri = Uri.parse(url)
                if (uri.scheme !in listOf("https", "http")) return false
                context.startActivity(Intent(Intent.ACTION_VIEW, uri))
                true
            }
            NativeCommandId.SHARE -> {
                val text = args["text"]?.label ?: return false
                val share =
                    Intent(Intent.ACTION_SEND)
                        .setType("text/plain")
                        .putExtra(Intent.EXTRA_TEXT, text)
                context.startActivity(Intent.createChooser(share, null))
                true
            }
            else -> false
        }
    }
}
