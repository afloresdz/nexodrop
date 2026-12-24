package app.nexo.engine

/**
 * El motor en Rust (`crates/nexo-mobile`), uno por proceso.
 * Los fallos llegan como `IOException` con un texto para la persona.
 */
internal object Native {
    init { System.loadLibrary("nexo_mobile") }

    @JvmStatic external fun start(config: String, phone: Phone)
    @JvmStatic external fun stop()
    /** El estado en JSON, o `null` si está parado. */
    @JvmStatic external fun snapshot(): String?
    /** Cumple una orden y espera a que termine: nunca en el hilo de la pantalla. */
    @JvmStatic external fun call(order: String): String
    @JvmStatic external fun shareImage(png: ByteArray, to: String?): Int
    @JvmStatic external fun clipImage(clip: Long): ByteArray?
}
