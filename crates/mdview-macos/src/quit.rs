//! Quitting on macOS without losing unsaved work.
//!
//! winit's application menu binds ⌘Q to `-[NSApplication terminate:]`, and winit does not
//! implement `applicationShouldTerminate:`, so ⌘Q, Quit in the Dock and logging out ended the
//! process without asking about unsaved documents. This module adds that method to winit's
//! delegate: it refuses the request and records it, and the app then closes its window the usual
//! way, which asks first.
//!
//! The app also has to leave through `terminate:` once closing is allowed. Closing the window
//! drops it while AppKit's run loop is still going, which can crash on Macs with a Touch Bar.

use std::ffi::{CStr, c_char};
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{class, msg_send, sel};

/// `NSTerminateCancel`.
const TERMINATE_CANCEL: usize = 0;
/// `NSTerminateNow`.
const TERMINATE_NOW: usize = 1;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static REQUESTED: AtomicBool = AtomicBool::new(false);
static ALLOWED: AtomicBool = AtomicBool::new(false);

unsafe extern "C-unwind" fn should_terminate(_delegate: &AnyObject, _selector: Sel, _sender: &AnyObject) -> usize {
    if ALLOWED.load(Ordering::SeqCst) {
        return TERMINATE_NOW;
    }
    log::info!("macOS asked the app to quit");
    REQUESTED.store(true, Ordering::SeqCst);
    crate::open_documents::wake();
    TERMINATE_CANCEL
}

/// Add `applicationShouldTerminate:` to the application delegate; call on the main thread once
/// the delegate exists.
pub fn install() {
    /// `NSUInteger (id, SEL, id)`.
    const TYPES: &CStr = c"Q@:@";
    // SAFETY: the shared application and its delegate are plain AppKit objects, used on the main
    // thread. `should_terminate` has the signature `TYPES` describes, and `class_addMethod`
    // refuses (returns false) rather than replacing an existing method.
    let added = unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        let Some(delegate) = delegate.as_ref() else {
            log::error!("quit handler: the application has no delegate");
            return;
        };
        let class: *const AnyClass = delegate.class();
        let method = should_terminate as unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) -> usize;
        let imp: Imp =
            std::mem::transmute::<unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) -> usize, Imp>(method);
        class_addMethod(
            class.cast_mut(),
            sel!(applicationShouldTerminate:),
            imp,
            TYPES.as_ptr().cast::<c_char>(),
        )
        .as_bool()
    };
    if added {
        INSTALLED.store(true, Ordering::SeqCst);
        log::info!("macOS quit handler installed");
    } else {
        log::error!("quit handler: the delegate already handles termination");
    }
}

/// Whether macOS asked to quit since the last call.
pub fn take_request() -> bool {
    REQUESTED.swap(false, Ordering::SeqCst)
}

/// Quit through `terminate:` on the next turn of the run loop. Returns `false`, doing nothing,
/// when the quit handler is not installed (tests, or a delegate that could not be extended).
pub fn terminate() -> bool {
    if !INSTALLED.load(Ordering::SeqCst) {
        return false;
    }
    if !ALLOWED.swap(true, Ordering::SeqCst) {
        // SAFETY: `terminate:` takes one object argument, which may be nil. Delaying it lets
        // winit finish the event it is handling, which `terminate:` requires.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![
                app,
                performSelector: sel!(terminate:),
                withObject: std::ptr::null_mut::<AnyObject>(),
                afterDelay: 0.0_f64
            ];
        }
    }
    true
}
