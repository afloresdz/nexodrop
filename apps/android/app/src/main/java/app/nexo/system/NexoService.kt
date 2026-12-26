package app.nexo.system

import android.Manifest.permission.POST_NOTIFICATIONS
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.media.MediaScannerConnection
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.wifi.WifiManager
import android.os.Build
import android.os.PowerManager
import androidx.core.app.ServiceCompat
import androidx.lifecycle.LifecycleService
import androidx.lifecycle.lifecycleScope
import app.nexo.App
import app.nexo.engine.Happened
import java.io.File
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** Mantiene Nexo disponible con la app cerrada, para recibir archivos y lo que copias en los demás equipos. */
class NexoService : LifecycleService() {
    private val nexo get() = App.nexo
    private lateinit var multicast: WifiManager.MulticastLock
    private lateinit var fast: WifiManager.WifiLock
    private lateinit var awake: PowerManager.WakeLock
    private lateinit var notices: Notices

    /** Oír los anuncios de la red gasta batería: solo con la pantalla encendida. Los equipos conocidos se
     *  reencuentran igual por su última dirección. */
    private val screen = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            val on = intent.action == Intent.ACTION_SCREEN_ON
            listen(on)
            if (on) changed.trySend(Unit)
        }
    }

    /** Wifi, datos o VPN que vienen y van. Android lo cuenta en varias veces; al motor le basta con una. */
    private val changed = Channel<Unit>(Channel.CONFLATED)
    private val networks = object : ConnectivityManager.NetworkCallback() {
        override fun onLinkPropertiesChanged(network: Network, links: LinkProperties) { changed.trySend(Unit) }
        override fun onLost(network: Network) { changed.trySend(Unit) }
    }

    override fun onCreate() {
        super.onCreate()
        notices = Notices(this)
        ServiceCompat.startForeground(this, Notices.STATUS, notices.status(null), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)

        val wifi = applicationContext.getSystemService(WifiManager::class.java)
        multicast = wifi.createMulticastLock("nexo").apply { setReferenceCounted(false) }
        @Suppress("DEPRECATION") // Su sustituto solo actúa con la app a la vista.
        fast = wifi.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "nexo").apply { setReferenceCounted(false) }
        val power = getSystemService(PowerManager::class.java)
        awake = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "nexo:envio").apply { setReferenceCounted(false) }
        listen(power.isInteractive)
        registerReceiver(screen, IntentFilter(Intent.ACTION_SCREEN_ON).apply { addAction(Intent.ACTION_SCREEN_OFF) })

        nexo.start()
        getSystemService(ConnectivityManager::class.java)
            .registerNetworkCallback(NetworkRequest.Builder().removeCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN).build(), networks)
        lifecycleScope.launch { for (one in changed) { delay(400); changed.tryReceive(); nexo.networkChanged() } }
        lifecycleScope.launch { delay(10_000); leaveIfUnwanted() }
        lifecycleScope.launch { nexo.events.collect(::tell) }
        lifecycleScope.launch { runCatching { App.updates.watch() } }
        lifecycleScope.launch {
            nexo.state.filterNotNull().map { s -> s.transfers.any { it.live } }.distinctUntilChanged().collectLatest(::hurry)
        }
        lifecycleScope.launch {
            // El sistema descarta avisos que se actualizan demasiado deprisa.
            nexo.state.filterNotNull().conflate().collect { notices.update(it); delay(500) }
        }
        lifecycleScope.launch {
            nexo.state.filterNotNull().map { s -> s.devices.filter { it.trusted } }
                .distinctUntilChanged { a, b -> a.map { Triple(it.id, it.name, it.look) } == b.map { Triple(it.id, it.name, it.look) } }
                .collectLatest { Shortcuts.publish(this@NexoService, it) }
        }
    }

    /** Quien prefiere no dejarlo en segundo plano solo lo tiene mientras lo usa y hasta que acaben sus envíos. */
    private suspend fun leaveIfUnwanted() {
        while (Settings(this).background || App.inUse || nexo.state.value?.transfers.orEmpty().any { it.live }) delay(10_000)
        stopSelf()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        super.onStartCommand(intent, flags, startId)
        return Service.START_STICKY
    }

    override fun onDestroy() {
        unregisterReceiver(screen)
        getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(networks)
        listen(false)
        if (fast.isHeld) fast.release()
        if (awake.isHeld) awake.release()
        nexo.stop()
        super.onDestroy()
    }

    private fun listen(on: Boolean) = if (on) multicast.acquire() else multicast.release()

    /** Con un envío en marcha, ni la wifi ni el procesador se duermen. */
    private suspend fun hurry(on: Boolean) {
        if (!on) {
            if (fast.isHeld) fast.release()
            if (awake.isHeld) awake.release()
            return
        }
        fast.acquire()
        while (true) {
            awake.acquire(10 * 60_000L)
            delay(9 * 60_000L)
        }
    }

    private fun tell(event: Happened) {
        if (event is Happened.Files) {
            // Así las fotos recibidas salen en la galería.
            val files = event.paths.map(::File).flatMap { f -> if (f.isDirectory) f.walk().filter(File::isFile).take(500).toList() else listOf(f) }
            MediaScannerConnection.scanFile(this, files.map { it.path }.toTypedArray(), null, null)
        }
        notices.tell(event)
    }

    companion object {
        /** Android puede negarse si la app no está a la vista: entonces queda solo el motor mientras viva el proceso. */
        fun start(context: Context) {
            runCatching { context.startForegroundService(Intent(context, NexoService::class.java)) }.onFailure { App.nexo.start() }
        }

        fun canNotify(context: Context) = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            context.checkSelfPermission(POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
    }
}
