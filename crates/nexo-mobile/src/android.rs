//! Puente con Kotlin: `app.nexo.engine.Native` son las funciones y `app.nexo.engine.Phone`, el teléfono.

use std::{
    fs::File,
    io,
    os::fd::{FromRawFd, OwnedFd},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::null_mut,
    sync::{Arc, Once, RwLock},
};

use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JByteArray, JClass, JObject, JString, JValue, JValueOwned},
    sys::{jbyteArray, jint, jlong, jstring},
};
use nexo_core::{DeviceId, Headset};
use serde_json::Value;

use crate::{Config, Engine, Phone};

struct Kotlin {
    vm: JavaVM,
    phone: GlobalRef,
}

/// Lo que se le pasa a Kotlin en cada llamada.
enum Arg<'a> {
    Text(&'a str),
    Bytes(&'a [u8]),
}

impl Kotlin {
    /// Llama a un método del teléfono. Una excepción de Kotlin vuelve como error, con su mensaje.
    fn call<T>(
        &self, name: &str, sig: &str, arg: Option<Arg<'_>>,
        read: impl FnOnce(&mut JNIEnv<'_>, JValueOwned<'_>) -> jni::errors::Result<T>,
    ) -> io::Result<T> {
        let mut env = self.vm.attach_current_thread_permanently().map_err(io::Error::other)?;
        // Los hilos del motor no vuelven a Java: sin marco propio, las referencias se acumularían.
        env.with_local_frame(16, |env| {
            let arg: Option<JObject<'_>> = match arg {
                Some(Arg::Text(t)) => Some(env.new_string(t)?.into()),
                Some(Arg::Bytes(b)) => Some(env.byte_array_from_slice(b)?.into()),
                None => None,
            };
            let args: Vec<JValue<'_, '_>> = arg.iter().map(JValue::Object).collect();
            let result = env.call_method(&self.phone, name, sig, &args);
            if let Ok(error) = env.exception_occurred()
                && !error.is_null()
            {
                env.exception_clear()?;
                let text = env.call_method(&error, "getMessage", "()Ljava/lang/String;", &[])?.l()?;
                let text = if text.is_null() { name.to_owned() } else { string(env, &text.into())? };
                return Ok(Err(io::Error::other(text)));
            }
            let value = result?;
            read(env, value).map(Ok)
        })
        .map_err(|e: jni::errors::Error| io::Error::other(e))?
    }

    fn run(&self, name: &str, arg: Option<Arg<'_>>) -> io::Result<()> {
        let sig = match arg {
            Some(Arg::Text(_)) => "(Ljava/lang/String;)V",
            Some(Arg::Bytes(_)) => "([B)V",
            None => "()V",
        };
        self.call(name, sig, arg, |_, _| Ok(()))
    }

    fn flag(&self, name: &str) -> bool {
        self.call(name, "()Z", None, |_, v| v.z()).unwrap_or(false)
    }
}

impl Phone for Kotlin {
    fn changed(&self) {
        let _ = self.run("changed", None);
    }
    fn event(&self, event: Value) {
        let _ = self.run("event", Some(Arg::Text(&event.to_string())));
    }
    fn battery(&self) -> Option<(u8, bool)> {
        // Los centenares dicen si está cargando; negativo, que no se sabe.
        let v = self.call("battery", "()I", None, |_, v| v.i()).ok()?;
        (v >= 0).then_some(((v % 1000).min(100) as u8, v >= 1000))
    }
    fn write_text(&self, text: &str) -> io::Result<()> {
        self.run("writeText", Some(Arg::Text(text)))
    }
    fn write_image(&self, png: &[u8]) -> io::Result<()> {
        self.run("writeImage", Some(Arg::Bytes(png)))
    }
    fn open(&self, uri: &str) -> io::Result<File> {
        let fd = self.call("open", "(Ljava/lang/String;)I", Some(Arg::Text(uri)), |_, v| v.i())?;
        if fd < 0 {
            return Err(io::Error::other("la app ya no presta el archivo"));
        }
        // SAFETY: Kotlin lo ha soltado con `detachFd`, así que solo lo cerramos nosotros.
        Ok(File::from(unsafe { OwnedFd::from_raw_fd(fd) }))
    }
    fn headsets(&self) -> io::Result<Vec<Headset>> {
        let raw = self.call("headsets", "()Ljava/lang/String;", None, |env, v| string(env, &v.l()?.into()))?;
        serde_json::from_str(&raw).map_err(io::Error::other)
    }
    fn connect(&self, address: &str) -> io::Result<()> {
        self.run("connect", Some(Arg::Text(address)))
    }
    fn disconnect(&self, address: &str) -> io::Result<()> {
        self.run("disconnect", Some(Arg::Text(address)))
    }
    fn playing(&self) -> bool {
        self.flag("playing")
    }
    fn in_call(&self) -> bool {
        self.flag("inCall")
    }
}

fn string(env: &mut JNIEnv<'_>, s: &JString<'_>) -> jni::errors::Result<String> {
    Ok(env.get_string(s)?.into())
}

/// Ejecuta `work` sin dejar que un fallo de Rust cruce a Java, donde tumbaría la app sin explicación.
fn guard<T>(env: &mut JNIEnv<'_>, fallback: T, work: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, String>) -> T {
    let error = match catch_unwind(AssertUnwindSafe(|| work(env))) {
        Ok(Ok(value)) => return value,
        Ok(Err(e)) => e,
        Err(_) => "fallo interno del motor".into(),
    };
    if !env.exception_check().unwrap_or(false) {
        let _ = env.throw_new("java/io/IOException", error);
    }
    fallback
}

/// Uno por proceso. Cada llamada toma su referencia: una orden larga no impide ni las demás ni pararlo.
static ENGINE: RwLock<Option<Arc<Engine>>> = RwLock::new(None);

fn engine() -> Result<Arc<Engine>, String> {
    ENGINE.read().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| "NexoDrop está detenido".into())
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_start(
    mut env: JNIEnv<'_>, _: JClass<'_>, config: JString<'_>, phone: JObject<'_>,
) {
    static LOG: Once = Once::new();
    LOG.call_once(|| {
        let filter = tracing_subscriber::EnvFilter::new("warn,nexo_core=info,nexo_mobile=info");
        let log = tracing_subscriber::fmt().with_env_filter(filter).with_ansi(false).without_time();
        let _ = log.with_writer(|| Logcat).try_init();
    });
    guard(&mut env, (), |env| {
        let mut current = ENGINE.write().unwrap_or_else(|e| e.into_inner());
        if current.is_some() {
            return Ok(());
        }
        let config: Config = serde_json::from_str(&string(env, &config).map_err(text)?).map_err(text)?;
        let phone = Kotlin { vm: env.get_java_vm().map_err(text)?, phone: env.new_global_ref(phone).map_err(text)? };
        *current = Some(Arc::new(Engine::start(config, Arc::new(phone))?));
        Ok(())
    });
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_stop(mut env: JNIEnv<'_>, _: JClass<'_>) {
    guard(&mut env, (), |_| {
        let engine = ENGINE.write().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(engine) = engine {
            engine.stop();
        }
        Ok(())
    });
}

/// El estado, o `null` si el motor está parado.
#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_snapshot(mut env: JNIEnv<'_>, _: JClass<'_>) -> jstring {
    guard(&mut env, null_mut(), |env| match engine() {
        Ok(engine) => env.new_string(engine.snapshot()).map(|s| s.into_raw()).map_err(text),
        Err(_) => Ok(null_mut()),
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_call(
    mut env: JNIEnv<'_>, _: JClass<'_>, order: JString<'_>,
) -> jstring {
    guard(&mut env, null_mut(), |env| {
        let order = string(env, &order).map_err(text)?;
        let reply = engine()?.call(&order)?;
        env.new_string(reply.to_string()).map(|s| s.into_raw()).map_err(text)
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_shareImage(
    mut env: JNIEnv<'_>, _: JClass<'_>, png: JByteArray<'_>, to: JString<'_>,
) -> jint {
    guard(&mut env, 0, |env| {
        let png = env.convert_byte_array(&png).map_err(text)?;
        let to = if to.is_null() { None } else { Some(string(env, &to).map_err(text)?.parse::<DeviceId>().map_err(text)?) };
        engine()?.share_image(png, to).map(|n| n as jint)
    })
}

/// La imagen copiada, o `null` si ya no está.
#[unsafe(no_mangle)]
extern "system" fn Java_app_nexo_engine_Native_clipImage(
    mut env: JNIEnv<'_>, _: JClass<'_>, clip: jlong,
) -> jbyteArray {
    guard(&mut env, null_mut(), |env| match engine()?.clip_image(clip as u64) {
        Some(png) => env.byte_array_from_slice(&png).map(|a| a.into_raw()).map_err(text),
        None => Ok(null_mut()),
    })
}

/// Los registros van al de Android, donde se leen con `adb logcat -s Nexo`.
struct Logcat;

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32;
}

impl io::Write for Logcat {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        if let Ok(text) = std::ffi::CString::new(line.trim_ascii_end()) {
            // SAFETY: dos cadenas terminadas en cero que viven durante la llamada. 4 es INFO.
            unsafe { __android_log_write(4, c"Nexo".as_ptr(), text.as_ptr()) };
        }
        Ok(line.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
