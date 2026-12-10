//! C ABI for the Vunes Engine runtime.
//!
//! The C# runtime P/Invokes these functions. Every entry point is panic-safe
//! and validates pointers; failures return 0/false/null and set the engine's
//! last error, which callers read with `vunes_engine_last_error`.

use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;
use vunes_core::{Engine, Transform2D, Vec2, VERSION};

/// Opaque handle owned by the caller until `vunes_engine_destroy`.
pub struct VunesEngine {
    engine: Engine,
    error: Option<CString>,
}

impl VunesEngine {
    fn set_error(&mut self, message: impl AsRef<str>) {
        self.error = CString::new(message.as_ref()).ok();
    }

    fn clear_error(&mut self) {
        self.error = None;
    }
}

fn version_string() -> &'static CStr {
    static VERSION_C: OnceLock<CString> = OnceLock::new();
    VERSION_C
        .get_or_init(|| CString::new(VERSION).expect("version has no NUL"))
        .as_c_str()
}

/// # Safety
/// Returns a borrowed pointer valid for the process lifetime. It must not be
/// passed to `vunes_string_free`.
#[no_mangle]
pub extern "C" fn vunes_version() -> *const c_char {
    version_string().as_ptr()
}

/// Creates an engine with the default 60 Hz fixed step.
#[no_mangle]
pub extern "C" fn vunes_engine_create() -> *mut VunesEngine {
    catch_unwind(|| {
        Box::into_raw(Box::new(VunesEngine {
            engine: Engine::new(),
            error: None,
        }))
    })
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn vunes_engine_create_with_fixed_step(step: f32) -> *mut VunesEngine {
    if !step.is_finite() || step <= 0.0 {
        return ptr::null_mut();
    }
    catch_unwind(|| {
        Box::into_raw(Box::new(VunesEngine {
            engine: Engine::new().with_fixed_step(step),
            error: None,
        }))
    })
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `handle` must come from `vunes_engine_create*` and must not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_destroy(handle: *mut VunesEngine) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| drop(Box::from_raw(handle))));
}

unsafe fn with_engine<T>(
    handle: *mut VunesEngine,
    default: T,
    body: impl FnOnce(&mut VunesEngine) -> T,
) -> T {
    let Some(handle) = handle.as_mut() else {
        return default;
    };
    match catch_unwind(AssertUnwindSafe(|| body(handle))) {
        Ok(value) => value,
        Err(_) => {
            handle.set_error("panic while executing an engine call");
            default
        }
    }
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_tick(handle: *mut VunesEngine, delta: f32) -> u32 {
    with_engine(handle, 0, |handle| handle.engine.tick(delta))
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_entity_count(handle: *mut VunesEngine) -> u32 {
    with_engine(handle, 0, |handle| handle.engine.world().len() as u32)
}

/// Returns the new entity id, or 0 on failure.
/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_spawn(handle: *mut VunesEngine, name: *const c_char) -> u64 {
    with_engine(handle, 0, |handle| {
        let Some(name) = c_string(name) else {
            handle.set_error("entity name is null or not valid UTF-8");
            return 0;
        };
        if name.trim().is_empty() {
            handle.set_error("entity name is empty");
            return 0;
        }
        handle.clear_error();
        handle.engine.spawn(name)
    })
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_despawn(handle: *mut VunesEngine, id: u64) -> i32 {
    with_engine(handle, 0, |handle| {
        if handle.engine.despawn(id) {
            handle.clear_error();
            1
        } else {
            handle.set_error(format!("entity {id} does not exist"));
            0
        }
    })
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_set_transform(
    handle: *mut VunesEngine,
    id: u64,
    x: f32,
    y: f32,
    rotation: f32,
    scale_x: f32,
    scale_y: f32,
) -> i32 {
    with_engine(handle, 0, |handle| {
        let transform = Transform2D {
            position: Vec2::new(x, y),
            rotation,
            scale: Vec2::new(scale_x, scale_y),
        };
        if !transform.is_finite() {
            handle.set_error("transform contains non-finite values");
            return 0;
        }
        if handle.engine.set_transform(id, transform) {
            handle.clear_error();
            1
        } else {
            handle.set_error(format!("entity {id} does not exist"));
            0
        }
    })
}

/// Writes `[x, y, rotation, scale_x, scale_y]` into `out` (5 floats).
/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_get_transform(
    handle: *mut VunesEngine,
    id: u64,
    out: *mut f32,
) -> i32 {
    with_engine(handle, 0, |handle| {
        if out.is_null() {
            handle.set_error("out pointer is null");
            return 0;
        }
        match handle.engine.world().transform(id) {
            Some(transform) => {
                let values = [
                    transform.position.x,
                    transform.position.y,
                    transform.rotation,
                    transform.scale.x,
                    transform.scale.y,
                ];
                ptr::copy_nonoverlapping(values.as_ptr(), out, values.len());
                handle.clear_error();
                1
            }
            None => {
                handle.set_error(format!("entity {id} does not exist"));
                0
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_set_sprite(
    handle: *mut VunesEngine,
    id: u64,
    texture: *const c_char,
    width: f32,
    height: f32,
    layer: i32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    visible: i32,
) -> i32 {
    with_engine(handle, 0, |handle| {
        let Some(texture) = c_string(texture) else {
            handle.set_error("sprite texture is null or not valid UTF-8");
            return 0;
        };
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            handle.set_error("sprite size must be positive and finite");
            return 0;
        }
        let sprite = vunes_core::Sprite {
            texture,
            size: Vec2::new(width, height),
            layer,
            color: vunes_core::Color::rgba(r, g, b, a).clamped(),
            visible: visible != 0,
        };
        if handle.engine.set_sprite(id, Some(sprite)) {
            handle.clear_error();
            1
        } else {
            handle.set_error(format!("entity {id} does not exist"));
            0
        }
    })
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_clear_sprite(handle: *mut VunesEngine, id: u64) -> i32 {
    with_engine(handle, 0, |handle| {
        if handle.engine.set_sprite(id, None) {
            handle.clear_error();
            1
        } else {
            handle.set_error(format!("entity {id} does not exist"));
            0
        }
    })
}

/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_load_scene_json(
    handle: *mut VunesEngine,
    json: *const c_char,
) -> i32 {
    with_engine(handle, 0, |handle| {
        let Some(json) = c_string(json) else {
            handle.set_error("scene JSON is null or not valid UTF-8");
            return 0;
        };
        match handle.engine.load_scene_json(&json) {
            Ok(()) => {
                handle.clear_error();
                1
            }
            Err(error) => {
                handle.set_error(error.to_string());
                0
            }
        }
    })
}

/// Returns a NUL-terminated scene JSON string, or null on failure.
/// # Safety
/// The returned pointer must be released with `vunes_string_free`.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_scene_json(
    handle: *mut VunesEngine,
    name: *const c_char,
) -> *mut c_char {
    with_engine(handle, ptr::null_mut(), |handle| {
        let Some(name) = c_string(name) else {
            handle.set_error("scene name is null or not valid UTF-8");
            return ptr::null_mut();
        };
        match handle.engine.scene_json(name) {
            Ok(json) => match CString::new(json) {
                Ok(json) => {
                    handle.clear_error();
                    json.into_raw()
                }
                Err(_) => {
                    handle.set_error("scene JSON contains a NUL byte");
                    ptr::null_mut()
                }
            },
            Err(error) => {
                handle.set_error(error.to_string());
                ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `value` must come from `vunes_engine_scene_json` and must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn vunes_string_free(value: *mut c_char) {
    if value.is_null() {
        return;
    }
    drop(CString::from_raw(value));
}

/// Returns the last error message, or null when there is none.
///
/// The pointer is borrowed: it is valid until the next call on the same handle
/// or until `vunes_engine_destroy`. Copy the string before calling again.
/// # Safety
/// `handle` must be a valid engine pointer and every pointer argument must be null or valid for its documented use.
#[no_mangle]
pub unsafe extern "C" fn vunes_engine_last_error(handle: *mut VunesEngine) -> *const c_char {
    match handle.as_ref() {
        Some(handle) => catch_unwind(AssertUnwindSafe(|| {
            handle
                .error
                .as_ref()
                .map(|error| error.as_ptr())
                .unwrap_or(ptr::null())
        }))
        .unwrap_or(ptr::null()),
        None => ptr::null(),
    }
}

unsafe fn c_string(value: *const c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }
    CStr::from_ptr(value).to_str().ok().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(value: &str) -> CString {
        CString::new(value).unwrap()
    }

    #[test]
    fn create_and_destroy_engine() {
        let handle = vunes_engine_create();
        assert!(!handle.is_null());
        unsafe {
            assert_eq!(vunes_engine_entity_count(handle), 0);
            vunes_engine_destroy(handle);
        }
    }

    #[test]
    fn spawn_transform_and_despawn_round_trip() {
        let handle = vunes_engine_create();
        let name = c("Player");
        unsafe {
            let id = vunes_engine_spawn(handle, name.as_ptr());
            assert_eq!(id, 1);
            assert_eq!(vunes_engine_entity_count(handle), 1);

            assert_eq!(
                vunes_engine_set_transform(handle, id, 3.0, 4.0, 0.5, 2.0, 2.0),
                1
            );
            let mut out = [0.0f32; 5];
            assert_eq!(vunes_engine_get_transform(handle, id, out.as_mut_ptr()), 1);
            assert_eq!(out, [3.0, 4.0, 0.5, 2.0, 2.0]);

            assert_eq!(vunes_engine_despawn(handle, id), 1);
            assert_eq!(vunes_engine_entity_count(handle), 0);
            vunes_engine_destroy(handle);
        }
    }

    #[test]
    fn invalid_input_sets_last_error() {
        let handle = vunes_engine_create();
        unsafe {
            assert_eq!(vunes_engine_spawn(handle, ptr::null()), 0);
            let error = vunes_engine_last_error(handle);
            assert!(!error.is_null());
            let message = CStr::from_ptr(error).to_str().unwrap();
            assert!(message.contains("null"));

            let name = c("A");
            let id = vunes_engine_spawn(handle, name.as_ptr());
            assert_eq!(
                vunes_engine_set_transform(handle, id, f32::NAN, 0.0, 0.0, 1.0, 1.0),
                0
            );
            vunes_engine_destroy(handle);
        }
    }

    #[test]
    fn scene_json_round_trip_through_ffi() {
        let handle = vunes_engine_create();
        let name = c("Hero");
        let scene_name = c("main");
        unsafe {
            let id = vunes_engine_spawn(handle, name.as_ptr());
            vunes_engine_set_transform(handle, id, 1.0, 2.0, 0.0, 1.0, 1.0);

            let json_ptr = vunes_engine_scene_json(handle, scene_name.as_ptr());
            assert!(!json_ptr.is_null());
            let json = CStr::from_ptr(json_ptr).to_str().unwrap().to_string();
            vunes_string_free(json_ptr);
            assert!(json.contains("Hero"));

            let json_c = c(&json);
            assert_eq!(vunes_engine_load_scene_json(handle, json_c.as_ptr()), 1);
            assert_eq!(vunes_engine_entity_count(handle), 1);
            vunes_engine_destroy(handle);
        }
    }

    #[test]
    fn sprite_and_version_helpers() {
        let handle = vunes_engine_create();
        let name = c("Actor");
        let texture = c("player.png");
        unsafe {
            let id = vunes_engine_spawn(handle, name.as_ptr());
            assert_eq!(
                vunes_engine_set_sprite(
                    handle,
                    id,
                    texture.as_ptr(),
                    16.0,
                    16.0,
                    2,
                    1.0,
                    0.5,
                    0.25,
                    1.0,
                    1
                ),
                1
            );
            assert_eq!(vunes_engine_clear_sprite(handle, id), 1);

            let version = CStr::from_ptr(vunes_version()).to_str().unwrap();
            assert_eq!(version, VERSION);
            vunes_engine_destroy(handle);
        }
    }

    #[test]
    fn null_handle_is_rejected() {
        unsafe {
            assert_eq!(vunes_engine_tick(ptr::null_mut(), 0.016), 0);
            assert_eq!(vunes_engine_entity_count(ptr::null_mut()), 0);
            assert!(vunes_engine_last_error(ptr::null_mut()).is_null());
            vunes_engine_destroy(ptr::null_mut());
        }
    }
}
