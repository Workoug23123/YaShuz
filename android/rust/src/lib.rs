use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use jni::JNIEnv;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use yamusic_core::api::auth;
use yamusic_core::config;
use yamusic_core::player::{Cmd, Player, Source};

static PLAYER: OnceLock<Player> = OnceLock::new();

fn player() -> Option<&'static Player> {
    PLAYER.get()
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_init(
    mut env: JNIEnv,
    _class: JClass,
    context: JObject,
    files_dir: JString,
    cache_dir: JString,
    sample_rate: jint,
) {
    if PLAYER.get().is_some() {
        return;
    }

    if let (Ok(vm), Ok(global_ctx)) = (env.get_java_vm(), env.new_global_ref(context)) {
        let vm_ptr = vm.get_java_vm_pointer().cast();
        let ctx_ptr = global_ctx.as_raw().cast();
        std::mem::forget(global_ctx);
        unsafe {
            ndk_context::initialize_android_context(vm_ptr, ctx_ptr);
        }
    }

    if sample_rate > 0 {
        yamusic_core::audio::output::set_device_rate(sample_rate as u32);
    }

    let files: String = env.get_string(&files_dir).map(Into::into).unwrap_or_default();
    let cache: String = env.get_string(&cache_dir).map(Into::into).unwrap_or_default();
    if !files.is_empty() && !cache.is_empty() {
        config::init(PathBuf::from(files), PathBuf::from(cache), config::Secrets::noop());
    }

    let _ = std::panic::catch_unwind(|| {
        let p = Player::spawn(Arc::new(|| {}));
        if let Some(tok) = config::Config::load().token {
            p.send(Cmd::Login(tok));
        }
        let _ = PLAYER.set(p);
    });
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_isLoggedIn(_env: JNIEnv, _class: JClass) -> jboolean {
    if config::Config::load().token.is_some() { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_startDeviceLogin(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let json = match auth::device_code("YaShuz Android", Some("Android")) {
        Ok(dc) => serde_json::json!({
            "ok": true,
            "device_code": dc.device_code,
            "user_code": dc.user_code,
            "verification_url": "https://ya.ru/device",
            "interval": dc.interval,
            "expires_in": dc.expires_in,
        })
        .to_string(),
        Err(e) => serde_json::json!({ "ok": false, "error": e }).to_string(),
    };
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_pollDeviceLogin(
    mut env: JNIEnv,
    _class: JClass,
    device_code: JString,
) -> jstring {
    let code: String = env.get_string(&device_code).map(Into::into).unwrap_or_default();
    let json = match auth::poll(&code) {
        auth::Poll::Pending => serde_json::json!({ "status": "pending" }).to_string(),
        auth::Poll::Failed(e) => serde_json::json!({ "status": "failed", "error": e }).to_string(),
        auth::Poll::Done(tok) => {
            let mut cfg = config::Config::load();
            cfg.token = Some(tok.access.clone());
            cfg.refresh_token = tok.refresh;
            cfg.token_expires = tok.expires_in.map(|sec| config::now_secs() + sec);
            cfg.save();
            if let Some(p) = player() {
                p.send(Cmd::Login(tok.access));
            }
            serde_json::json!({ "status": "ok" }).to_string()
        }
    };
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_playWave(_env: JNIEnv, _class: JClass) {
    if let Some(p) = player() {
        p.send(Cmd::Wave(Source::Wave));
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_togglePlay(_env: JNIEnv, _class: JClass) {
    if let Some(p) = player() {
        p.send(Cmd::PlayPause);
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_next(_env: JNIEnv, _class: JClass) {
    if let Some(p) = player() {
        p.send(Cmd::Next);
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_prev(_env: JNIEnv, _class: JClass) {
    if let Some(p) = player() {
        p.send(Cmd::Prev);
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_seek(_env: JNIEnv, _class: JClass, seconds: jfloat) {
    if let Some(p) = player() {
        let _ = p.seek(seconds.max(0.0));
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_setVolume(_env: JNIEnv, _class: JClass, volume: jfloat) {
    if let Some(p) = player() {
        p.send(Cmd::Volume(volume.clamp(0.0, 1.0)));
    }
}

#[no_mangle]
pub extern "system" fn Java_ru_yashuz_app_YaShuzNative_statusJson(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let json = if let Some(p) = player() {
        let s = p.state();
        let (title, artists, cover) = match &s.track {
            Some(t) => (
                t.title.clone(),
                t.artists.clone(),
                t.cover_url(400).unwrap_or_default(),
            ),
            None => (String::new(), String::new(), String::new()),
        };
        serde_json::json!({
            "playing": s.playing,
            "title": title,
            "artists": artists,
            "cover": cover,
            "position": s.position,
            "duration": s.duration,
            "volume": s.volume,
        })
        .to_string()
    } else {
        "{}".to_string()
    };

    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
