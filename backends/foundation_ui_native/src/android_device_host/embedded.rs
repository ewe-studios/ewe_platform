//! Call the common Kotlin adapter from an attached host thread.

use super::DeviceError;
use jni::{
    errors::Error,
    jni_sig, jni_str,
    objects::{JByteArray, JClass, JObject},
    refs::Global,
    Env, InitArgsBuilder, JValue, JavaVM,
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

static JVM_START: Mutex<()> = Mutex::new(());

pub(super) struct Runtime {
    inner: Arc<Session>,
}

struct Session {
    jvm: JavaVM,
    adapter: Global<JObject<'static>>,
    loader: Global<JObject<'static>>,
    closed: AtomicBool,
}

impl Runtime {
    pub(super) fn new(library: &Path, jar: &Path, limit: usize) -> Result<Self, DeviceError> {
        let jar = jar.to_str().ok_or(DeviceError::InvalidConfig)?;
        let limit = i32::try_from(limit).map_err(|_| DeviceError::InvalidConfig)?;
        let _startup = JVM_START
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let jvm = if let Ok(existing) = JavaVM::singleton() {
            existing
        } else {
            let args = InitArgsBuilder::new()
                .build()
                .map_err(|error| DeviceError::Startup(error.to_string()))?;
            JavaVM::with_libjvm(args, || Ok(library))
                .map_err(|error| DeviceError::Startup(error.to_string()))?
        };
        let (adapter, loader) = jvm
            .attach_current_thread_for_scope(|env| {
                checked(env, |env| {
                    let (class, loader) = load_adapter(env, jar)?;
                    let adapter = env.new_object(class, jni_sig!("(I)V"), &[JValue::Int(limit)])?;
                    Ok((env.new_global_ref(adapter)?, env.new_global_ref(loader)?))
                })
            })
            .map_err(|error| DeviceError::Startup(error.to_string()))?;
        Ok(Self {
            inner: Arc::new(Session {
                jvm,
                adapter,
                loader,
                closed: AtomicBool::new(false),
            }),
        })
    }

    pub(super) fn worker(&self) -> Worker {
        Worker(self.inner.clone())
    }

    pub(super) fn close(&self) -> Result<(), DeviceError> {
        if self.inner.closed.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        self.inner
            .jvm
            .attach_current_thread_for_scope(|env| {
                let adapter = checked(env, |env| {
                    env.call_method(
                        self.inner.adapter.as_obj(),
                        jni_str!("close"),
                        jni_sig!("()V"),
                        &[],
                    )?;
                    Ok(())
                });
                let loader = checked(env, |env| {
                    env.call_method(
                        self.inner.loader.as_obj(),
                        jni_str!("close"),
                        jni_sig!("()V"),
                        &[],
                    )?;
                    Ok(())
                });
                adapter?;
                loader?;
                Ok::<(), Error>(())
            })
            .map_err(|error| DeviceError::Connection(error.to_string()))
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            tracing::error!(%error, "Could not close the embedded device adapter.");
        }
    }
}

pub(super) struct Worker(Arc<Session>);

impl Worker {
    pub(super) fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, DeviceError> {
        self.0
            .jvm
            .attach_current_thread_for_scope(|env| {
                checked(env, |env| {
                    let input = env.byte_array_from_slice(bytes)?;
                    let result = env.call_method(
                        self.0.adapter.as_obj(),
                        jni_str!("exchange"),
                        jni_sig!("([B)[B"),
                        &[JValue::Object(input.as_ref())],
                    )?;
                    let output = env.cast_local::<JByteArray>(result.l()?)?;
                    env.convert_byte_array(output)
                })
            })
            .map_err(|error| DeviceError::Connection(error.to_string()))
    }
}

fn load_adapter<'a>(
    env: &mut Env<'a>,
    jar: &str,
) -> jni::errors::Result<(JClass<'a>, JObject<'a>)> {
    let jar = env.new_string(jar)?;
    let path = env.new_object(
        jni_str!("java/io/File"),
        jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(jar.as_ref())],
    )?;
    let uri = env
        .call_method(&path, jni_str!("toURI"), jni_sig!("()Ljava/net/URI;"), &[])?
        .l()?;
    let url = env
        .call_method(&uri, jni_str!("toURL"), jni_sig!("()Ljava/net/URL;"), &[])?
        .l()?;
    let urls = env.new_object_array(1, jni_str!("java/net/URL"), &url)?;
    let parent = env
        .call_static_method(
            jni_str!("java/lang/ClassLoader"),
            jni_str!("getPlatformClassLoader"),
            jni_sig!("()Ljava/lang/ClassLoader;"),
            &[],
        )?
        .l()?;
    let loader = env.new_object(
        jni_str!("java/net/URLClassLoader"),
        jni_sig!("([Ljava/net/URL;Ljava/lang/ClassLoader;)V"),
        &[JValue::Object(urls.as_ref()), JValue::Object(&parent)],
    )?;
    let name = env.new_string("ewe.android.host.BridgeSession")?;
    let class = env
        .call_method(
            &loader,
            jni_str!("loadClass"),
            jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
            &[JValue::Object(name.as_ref())],
        )?
        .l()?;
    Ok((env.cast_local::<JClass>(class)?, loader))
}

fn checked<T>(
    env: &mut Env<'_>,
    call: impl FnOnce(&mut Env<'_>) -> jni::errors::Result<T>,
) -> jni::errors::Result<T> {
    let result = call(env);
    if matches!(result, Err(Error::JavaException)) {
        env.exception_clear();
    }
    result
}
