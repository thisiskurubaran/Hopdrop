//! JNI functions for the Android app. See Native.kt.

use std::sync::OnceLock;

use jni::{
    JNIEnv,
    objects::{JClass, JObject, JString},
    sys::jstring,
};

/// iroh reads Android's DNS settings through the JVM. Call before `start`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_hopdrop_Native_prepare<'a>(
    env: JNIEnv<'a>,
    _: JClass<'a>,
    context: JObject<'a>,
) {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let (Ok(vm), Ok(global)) = (env.get_java_vm(), env.new_global_ref(context)) else {
            // iroh then falls back to public DNS servers.
            return;
        };
        // Leaked on purpose: iroh needs this reference for the whole process.
        let global = std::mem::ManuallyDrop::new(global);
        // SAFETY: the JVM and the leaked global reference live until exit.
        unsafe {
            iroh::dns::install_android_jni_context(
                vm.get_java_vm_pointer().cast(),
                global.as_obj().as_raw().cast(),
            )
        };
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_hopdrop_Native_call<'a>(
    mut env: JNIEnv<'a>,
    _: JClass<'a>,
    command: JString<'a>,
) -> jstring {
    let command: String = match env.get_string(&command) {
        Ok(command) => command.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    match env.new_string(crate::call(&command)) {
        Ok(text) => text.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}
