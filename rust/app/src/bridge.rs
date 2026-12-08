//! Thin layer over the Java `ApkInstaller` class (Android only). Desktop builds get harmless stubs.
#[cfg(target_os = "android")]
mod imp {
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::JNIEnv;

    fn with<R>(f: impl FnOnce(&mut JNIEnv, &JObject, &JClass) -> Option<R>) -> Option<R> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let act = unsafe { JObject::from_raw(ctx.context().cast()) };
        let cl = env.call_method(&act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).ok()?.l().ok()?;
        let name = env.new_string("com.youtubesim.game.ApkInstaller").ok()?;
        let cls = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)]).ok()?.l().ok()?;
        let cls = JClass::from(cls);
        f(&mut env, &act, &cls)
    }
    fn s_string(env: &mut JNIEnv, o: JObject) -> Option<String> {
        if o.is_null() { return None; }
        env.get_string(&JString::from(o)).ok().map(|s| s.into())
    }
    pub fn available() -> bool { true }
    pub fn version_code() -> i32 {
        with(|e, a, c| e.call_static_method(c, "versionCode", "(Landroid/content/Context;)I", &[JValue::Object(a)]).ok()?.i().ok()).unwrap_or(0)
    }
    pub fn version_name() -> String {
        with(|e, a, c| { let o = e.call_static_method(c, "versionName", "(Landroid/content/Context;)Ljava/lang/String;", &[JValue::Object(a)]).ok()?.l().ok()?; s_string(e, o) }).unwrap_or_default()
    }
    pub fn can_install() -> bool {
        with(|e, a, c| e.call_static_method(c, "canInstall", "(Landroid/content/Context;)Z", &[JValue::Object(a)]).ok()?.z().ok()).unwrap_or(false)
    }
    pub fn open_settings() { with(|e, a, c| e.call_static_method(c, "openSettings", "(Landroid/content/Context;)V", &[JValue::Object(a)]).ok().map(|_| ())); }
    pub fn fetch_start(url: &str) {
        with(|e, _a, c| { let u = e.new_string(url).ok()?; e.call_static_method(c, "fetchAsync", "(Ljava/lang/String;)V", &[JValue::Object(&u)]).ok().map(|_| ()) });
    }
    pub fn fetched() -> Option<String> {
        with(|e, _a, c| { let o = e.call_static_method(c, "fetched", "()Ljava/lang/String;", &[]).ok()?.l().ok()?; s_string(e, o) })
    }
    pub fn download_start(url: &str, sha: &str) {
        with(|e, a, c| { let u = e.new_string(url).ok()?; let h = e.new_string(sha).ok()?;
            e.call_static_method(c, "download", "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)V", &[JValue::Object(a), JValue::Object(&u), JValue::Object(&h)]).ok().map(|_| ()) });
    }
    pub fn progress() -> i32 { with(|e, _a, c| e.call_static_method(c, "progress", "()I", &[]).ok()?.i().ok()).unwrap_or(-2) }
    pub fn done_total() -> (i64, i64) {
        with(|e, _a, c| { let d = e.call_static_method(c, "done", "()J", &[]).ok()?.j().ok()?; let t = e.call_static_method(c, "total", "()J", &[]).ok()?.j().ok()?; Some((d, t)) }).unwrap_or((0, 0))
    }
    pub fn error() -> String {
        with(|e, _a, c| { let o = e.call_static_method(c, "error", "()Ljava/lang/String;", &[]).ok()?.l().ok()?; s_string(e, o) }).unwrap_or_default()
    }
    pub fn install() { with(|e, a, c| e.call_static_method(c, "install", "(Landroid/content/Context;)V", &[JValue::Object(a)]).ok().map(|_| ())); }
}
#[cfg(not(target_os = "android"))]
mod imp {
    pub fn available() -> bool { false }
    pub fn version_code() -> i32 { 0 }
    pub fn version_name() -> String { "desktop".into() }
    pub fn can_install() -> bool { false }
    pub fn open_settings() {}
    pub fn fetch_start(_: &str) {}
    pub fn fetched() -> Option<String> { None }
    pub fn download_start(_: &str, _: &str) {}
    pub fn progress() -> i32 { -1 }
    pub fn done_total() -> (i64, i64) { (0, 0) }
    pub fn error() -> String { String::new() }
    pub fn install() {}
}
pub use imp::*;
