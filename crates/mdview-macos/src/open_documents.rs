//! Files opened from Finder, the Dock, or `open` on macOS.
//!
//! macOS does not put those files in `argv`: it sends an "open documents" Apple Event
//! (`kAEOpenDocuments`). winit does not handle it, so AppKit answered "MD View cannot open files
//! in the Markdown Document format". This module installs a handler for that event and queues
//! the paths; the app takes them every frame, like paths forwarded by a second instance.
//!
//! Apple's guidance is to install the handler in `applicationWillFinishLaunching:`: AppKit's
//! own handlers are installed before it, and the event for the launch documents arrives after.
//! The delegate belongs to winit, so the handler is installed from an observer of
//! `NSApplicationWillFinishLaunchingNotification`, registered before the event loop starts.

use std::ffi::{CStr, c_char};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{ClassType, class, define_class, msg_send, sel};

/// `kCoreEventClass` ('aevt').
const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
/// `kAEOpenDocuments` ('odoc').
const OPEN_DOCUMENTS: u32 = u32::from_be_bytes(*b"odoc");
/// `keyDirectObject` ('----').
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static WAKE: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "MDViewOpenDocuments"]
    struct OpenDocuments;

    impl OpenDocuments {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &AnyObject) {
            // SAFETY: the shared manager exists in every AppKit process; `self` lives forever
            // (it is leaked in `install`) and implements the selector with the right signature.
            unsafe {
                let manager: *mut AnyObject = msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
                let _: () = msg_send![
                    manager,
                    setEventHandler: self,
                    andSelector: sel!(handleOpenDocuments:withReplyEvent:),
                    forEventClass: CORE_EVENT_CLASS,
                    andEventID: OPEN_DOCUMENTS
                ];
            }
            log::info!("macOS open-documents handler installed");
            crate::quit::install();
        }

        #[unsafe(method(handleOpenDocuments:withReplyEvent:))]
        fn handle_open_documents(&self, event: &AnyObject, _reply: &AnyObject) {
            // SAFETY: `event` is the NSAppleEventDescriptor AppKit passes to the handler.
            let paths = unsafe { file_paths(event) };
            log::info!("macOS open documents: {paths:?}");
            if let Ok(mut pending) = PENDING.lock() {
                pending.extend(paths);
            }
            wake();
        }
    }
);

/// Ask the UI for a frame.
pub fn wake() {
    if let Some(wake) = WAKE.get() {
        wake();
    }
}

/// Listen for launch and install the open-documents handler; call once, before `run_native`.
pub fn install(wake: impl Fn() + Send + Sync + 'static) {
    let _ = WAKE.set(Box::new(wake));
    // SAFETY: plain Foundation calls on the main thread before the event loop runs. The observer
    // is leaked on purpose: NSNotificationCenter and NSAppleEventManager do not retain it.
    unsafe {
        let observer: Retained<OpenDocuments> = msg_send![OpenDocuments::class(), new];
        let observer = Retained::into_raw(observer);
        let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
        let name = ns_string(c"NSApplicationWillFinishLaunchingNotification");
        let _: () = msg_send![
            center,
            addObserver: observer,
            selector: sel!(applicationWillFinishLaunching:),
            name: name,
            object: std::ptr::null_mut::<AnyObject>()
        ];
    }
}

/// The paths received since the last call.
pub fn take_paths() -> Vec<PathBuf> {
    PENDING
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default()
}

/// The file paths in the direct object of an open-documents event.
///
/// # Safety
/// `event` must be an `NSAppleEventDescriptor`.
unsafe fn file_paths(event: &AnyObject) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // SAFETY: standard NSAppleEventDescriptor and NSURL messages; nil results are checked.
    unsafe {
        let direct: *mut AnyObject = msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT];
        if direct.is_null() {
            return paths;
        }
        // Usually a list of file URLs; a single document may also come as one descriptor.
        let count: isize = msg_send![direct, numberOfItems];
        let items: Vec<*mut AnyObject> = if count > 0 {
            // Descriptor lists are 1-based.
            (1..=count)
                .map(|index| msg_send![direct, descriptorAtIndex: index])
                .collect()
        } else {
            vec![direct]
        };
        for item in items.into_iter().filter(|item| !item.is_null()) {
            if let Some(path) = file_path(item) {
                paths.push(path);
            }
        }
    }
    paths
}

/// The file path of one descriptor (a file URL, alias, or bookmark AppKit can coerce).
///
/// # Safety
/// `item` must be a non-nil `NSAppleEventDescriptor`.
unsafe fn file_path(item: *mut AnyObject) -> Option<PathBuf> {
    // SAFETY: `fileURLValue` (macOS 10.11+) coerces the descriptor to a file URL or returns nil;
    // `path` is an NSURL method returning an NSString or nil.
    unsafe {
        let url: *mut AnyObject = msg_send![item, fileURLValue];
        if url.is_null() {
            log::warn!("macOS open documents: an item is not a file URL");
            return None;
        }
        let path: *mut AnyObject = msg_send![url, path];
        rust_string(path).map(PathBuf::from)
    }
}

/// An autoreleased `NSString` from a C string.
///
/// # Safety
/// Call on a thread with an autorelease pool (the main thread here).
unsafe fn ns_string(text: &CStr) -> *mut AnyObject {
    let class: &AnyClass = class!(NSString);
    // SAFETY: `text` is NUL-terminated UTF-8.
    unsafe { msg_send![class, stringWithUTF8String: text.as_ptr()] }
}

/// The UTF-8 contents of an `NSString`, or `None` for nil.
///
/// # Safety
/// `string` must be nil or an `NSString`.
unsafe fn rust_string(string: *mut AnyObject) -> Option<String> {
    if string.is_null() {
        return None;
    }
    // SAFETY: `string` is a non-nil NSString; UTF8String lives as long as the autorelease pool.
    let bytes: *const c_char = unsafe { msg_send![string, UTF8String] };
    if bytes.is_null() {
        return None;
    }
    // SAFETY: NUL-terminated by Foundation.
    Some(unsafe { CStr::from_ptr(bytes) }.to_string_lossy().into_owned())
}
