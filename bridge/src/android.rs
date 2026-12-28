//! JNI functions for the Android app. See Native.kt.

use std::sync::OnceLock;

use jni::{
    EnvUnowned, Outcome,
    errors::Result,
    objects::{JClass, JObject, JString},
    sys::jstring,
};

/// iroh reads Android's DNS settings through the JVM. Call before `start`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_hopdrop_Native_prepare<'a>(
    mut env: EnvUnowned<'a>,
    _: JClass<'a>,
    context: JObject<'a>,
) {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let found = env.with_env(|env| -> Result<_> {
            // `into_raw` leaks on purpose: iroh needs this reference for the whole process.
            Ok((env.get_java_vm()?.get_raw(), env.new_global_ref(context)?.into_raw()))
        });
        let Outcome::Ok((vm, context)) = found.into_outcome() else {
            // iroh then falls back to public DNS servers.
            return;
        };
        // SAFETY: the JVM and the leaked global reference live until exit.
        unsafe { iroh::dns::install_android_jni_context(vm.cast(), context.cast()) };
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_hopdrop_Native_call<'a>(
    mut env: EnvUnowned<'a>,
    _: JClass<'a>,
    command: JString<'a>,
) -> jstring {
    let reply = env.with_env(|env| -> Result<_> {
        let command = command.try_to_string(env)?;
        Ok(env.new_string(crate::call(&command))?.into_raw())
    });
    match reply.into_outcome() {
        Outcome::Ok(text) => text,
        _ => std::ptr::null_mut(),
    }
}
