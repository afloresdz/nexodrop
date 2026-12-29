package app.nexo.system

import android.Manifest.permission.BLUETOOTH_CONNECT
import android.annotation.SuppressLint
import android.bluetooth.BluetoothA2dp
import android.bluetooth.BluetoothClass.Device.Major
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.SystemClock
import java.io.IOException
import java.lang.reflect.InvocationTargetException
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.put

/**
 * Cascos Bluetooth. Android no ofrece una API pública para conectarlos: `connect` y `disconnect` existen,
 * están abiertas a las apps y piden solo BLUETOOTH_CONNECT, pero cada marca puede cerrarlas.
 */
@SuppressLint("MissingPermission")
class Headsets(private val context: Context) {
    private val adapter = context.getSystemService(BluetoothManager::class.java)?.adapter
    @Volatile private var music: BluetoothProfile? = null
    @Volatile private var calls: BluetoothProfile? = null
    @Volatile private var asked = false

    val present get() = adapter != null
    val allowed get() = present &&
        (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || context.checkSelfPermission(BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED)

    fun list(): String {
        val a2dp = service()
        val list = if (!allowed || adapter?.isEnabled != true) emptyList() else runCatching { adapter!!.bondedDevices.filter(::wearable) }.getOrDefault(emptyList())
        return buildJsonArray {
            for (d in list) addJsonObject {
                put("address", d.address)
                put("name", d.alias ?: d.name ?: "Cascos")
                put("connected", a2dp?.getConnectionState(d) == BluetoothProfile.STATE_CONNECTED)
                battery(d)?.let { put("battery", it) }
                // Los mismos cascos pueden estar dos veces: el motor deja una.
                if (d.type == BluetoothDevice.DEVICE_TYPE_LE) put("low_energy", true)
            }
        }.toString()
    }

    fun connect(address: String) {
        val device = find(address)
        order(music, "connect", device)
        runCatching { order(calls, "connect", device) } // Las llamadas las reserva Android para sí; se intenta.
        wait(device, BluetoothProfile.STATE_CONNECTED, 8_000, "los cascos no responden")
    }

    fun disconnect(address: String) {
        val device = find(address)
        runCatching { order(calls, "disconnect", device) }
        order(music, "disconnect", device)
        wait(device, BluetoothProfile.STATE_DISCONNECTED, 4_000, "el móvil no suelta los cascos")
    }

    private fun find(address: String): BluetoothDevice {
        if (!allowed) throw IOException("falta el permiso de Bluetooth en el móvil")
        if (adapter?.isEnabled != true) throw IOException("el Bluetooth del móvil está apagado")
        service() ?: throw IOException("el Bluetooth del móvil no está listo")
        return adapter.bondedDevices.find { it.address == address } ?: throw IOException("empareja antes los cascos con el móvil")
    }

    private fun order(profile: BluetoothProfile?, name: String, device: BluetoothDevice) {
        profile ?: throw IOException("el Bluetooth del móvil no está listo")
        val done = try {
            profile.javaClass.getMethod(name, BluetoothDevice::class.java).invoke(profile, device) as Boolean
        } catch (e: ReflectiveOperationException) {
            val why = (e as? InvocationTargetException)?.targetException ?: e
            throw IOException("este móvil no deja que las apps cambien los cascos", why)
        }
        if (!done) throw IOException("el móvil ha rechazado el cambio")
    }

    private fun wait(device: BluetoothDevice, state: Int, ms: Long, error: String) {
        val end = SystemClock.elapsedRealtime() + ms
        while (music?.getConnectionState(device) != state) {
            if (SystemClock.elapsedRealtime() > end) throw IOException(error)
            Thread.sleep(150)
        }
    }

    /** El sistema entrega el servicio de música un poco después de pedirlo. */
    private fun service(): BluetoothA2dp? {
        if (!asked && allowed && adapter?.isEnabled == true) {
            asked = true
            val listener = object : BluetoothProfile.ServiceListener {
                override fun onServiceConnected(profile: Int, proxy: BluetoothProfile) {
                    if (profile == BluetoothProfile.A2DP) music = proxy else calls = proxy
                }
                override fun onServiceDisconnected(profile: Int) {
                    if (profile == BluetoothProfile.A2DP) music = null else calls = null
                    asked = false
                }
            }
            adapter.getProfileProxy(context, listener, BluetoothProfile.A2DP)
            adapter.getProfileProxy(context, listener, BluetoothProfile.HEADSET)
        }
        return music as? BluetoothA2dp
    }

    private fun wearable(d: BluetoothDevice): Boolean {
        val c = d.bluetoothClass ?: return false
        return c.majorDeviceClass == Major.AUDIO_VIDEO && c.deviceClass !in NOT_WORN
    }

    private fun battery(d: BluetoothDevice): Int? =
        runCatching { BluetoothDevice::class.java.getMethod("getBatteryLevel").invoke(d) as Int }.getOrNull()?.takeIf { it in 0..100 }

    private companion object {
        /** Altavoces, coches y televisores también son «audio», pero nadie se los pasa de un equipo a otro. */
        val NOT_WORN = setOf(
            android.bluetooth.BluetoothClass.Device.AUDIO_VIDEO_LOUDSPEAKER,
            android.bluetooth.BluetoothClass.Device.AUDIO_VIDEO_CAR_AUDIO,
            android.bluetooth.BluetoothClass.Device.AUDIO_VIDEO_HIFI_AUDIO,
            android.bluetooth.BluetoothClass.Device.AUDIO_VIDEO_SET_TOP_BOX,
            android.bluetooth.BluetoothClass.Device.AUDIO_VIDEO_VIDEO_DISPLAY_AND_LOUDSPEAKER,
        )
    }
}
