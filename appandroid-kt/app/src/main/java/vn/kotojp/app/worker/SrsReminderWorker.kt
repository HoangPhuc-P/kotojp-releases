package vn.kotojp.app.worker

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.KotoJpCore
import vn.kotojp.app.MainActivity
import vn.kotojp.app.R
import java.io.File
import java.util.concurrent.TimeUnit

class SrsReminderWorker(
    appContext: Context,
    params: WorkerParameters
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result = withContext(Dispatchers.IO) {
        val newDb = File(applicationContext.filesDir, "kotojp.db")
        val legacyDb = File(applicationContext.filesDir, "nihongo.db")
        val dbFile = if (newDb.exists()) newDb else legacyDb
        if (!dbFile.exists()) return@withContext Result.success()

        try {
            System.loadLibrary("kotojp_core")
            val (enabled, dueCount, streakDays) = KotoJpCore.open(dbFile.absolutePath).use { core ->
                val remEnabled = core.getSetting("reminders_enabled") != "false"
                val stats = core.getDashboardStats()
                Triple(remEnabled, stats.dueCount, stats.streakDays)
            }
            if (enabled && dueCount > 0 && canPostNotifications()) {
                showNotification(dueCount, streakDays)
            }
            Result.success()
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            Result.retry()
        }
    }

    private fun canPostNotifications(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            ContextCompat.checkSelfPermission(
                applicationContext,
                Manifest.permission.POST_NOTIFICATIONS
            ) == PackageManager.PERMISSION_GRANTED
        } else {
            true
        }
    }

    private fun showNotification(dueCount: Int, streakDays: Int) {
        val nm = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val channelId = "kotojp_srs_reminder"
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val ch = NotificationChannel(
                channelId,
                "Nhắc ôn tập hàng ngày",
                NotificationManager.IMPORTANCE_DEFAULT
            )
            nm.createNotificationChannel(ch)
        }

        val intent = Intent(applicationContext, MainActivity::class.java).apply {
            putExtra("open_tab", "practice")
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val pi = PendingIntent.getActivity(
            applicationContext,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val notif = NotificationCompat.Builder(applicationContext, channelId)
            .setSmallIcon(R.drawable.ic_ui_app_mark)
            .setContentTitle("Đến giờ ôn tập KotoJP!")
            .setContentText("Bạn có $dueCount thẻ đến giờ ôn rồi (Chuỗi $streakDays ngày).")
            .setContentIntent(pi)
            .setAutoCancel(true)
            .build()

        nm.notify(1001, notif)
    }

    companion object {
        private const val WORK_NAME = "kotojp_srs_daily"

        fun scheduleDaily(context: Context) {
            val req = PeriodicWorkRequestBuilder<SrsReminderWorker>(12, TimeUnit.HOURS).build()
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                WORK_NAME,
                ExistingPeriodicWorkPolicy.KEEP,
                req
            )
        }

        fun cancelDaily(context: Context) {
            WorkManager.getInstance(context).cancelUniqueWork(WORK_NAME)
        }
    }
}
