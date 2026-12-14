package vn.kotojp.app.worker

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import vn.kotojp.app.MainActivity
import vn.kotojp.app.R
import uniffi.kotojp_core.KotoJpCore
import java.io.File
import java.util.concurrent.TimeUnit

class SrsReminderWorker(
    appContext: Context,
    params: WorkerParameters
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val newDb = File(applicationContext.filesDir, "kotojp.db")
        val legacyDb = File(applicationContext.filesDir, "nihongo.db")
        val dbFile = if (newDb.exists()) newDb else legacyDb
        if (!dbFile.exists()) return Result.success()

        return try {
            val core = KotoJpCore.open(dbFile.absolutePath)
            val stats = core.getDashboardStats()
            if (stats.dueCount > 0) {
                showNotification(stats.dueCount, stats.streakDays)
            }
            Result.success()
        } catch (_: Exception) {
            Result.success()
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

        val intent = Intent(applicationContext, MainActivity::class.java)
        val pi = PendingIntent.getActivity(
            applicationContext,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val notif = NotificationCompat.Builder(applicationContext, channelId)
            .setSmallIcon(R.drawable.ic_ui_flame)
            .setContentTitle("Đến giờ ôn tập KotoJP!")
            .setContentText("Bạn có $dueCount thẻ đến giờ ôn rồi (Chuỗi $streakDays ngày)!")
            .setContentIntent(pi)
            .setAutoCancel(true)
            .build()

        nm.notify(1001, notif)
    }

    companion object {
        fun scheduleDaily(context: Context) {
            val req = PeriodicWorkRequestBuilder<SrsReminderWorker>(12, TimeUnit.HOURS).build()
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                "kotojp_srs_daily",
                ExistingPeriodicWorkPolicy.KEEP,
                req
            )
        }
    }
}
