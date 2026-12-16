// The Mac locking its screen or going to sleep.

use objc2::{define_class, msg_send, rc::Retained, sel, AnyThread, DefinedClass};
use objc2_app_kit::{NSWorkspace, NSWorkspaceWillSleepNotification};
use objc2_foundation::{
    ns_string, NSDistributedNotificationCenter, NSNotification,
    NSNotificationSuspensionBehavior, NSObject,
};
use tauri::AppHandle;

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "OrioleSessionObserver"]
    #[ivars = AppHandle]
    struct SessionObserver;

    impl SessionObserver {
        #[unsafe(method(sessionLocked:))]
        fn locked(&self, _notification: &NSNotification) {
            super::session_locked(self.ivars());
        }
    }
);

pub fn watch(app: &AppHandle) {
    let observer = SessionObserver::alloc().set_ivars(app.clone());
    let observer: Retained<SessionObserver> = unsafe { msg_send![super(observer), init] };
    unsafe {
        // Told at once. Otherwise an app in the background would hear of it only
        // when it comes to the front, after the Mac has been unlocked.
        NSDistributedNotificationCenter::defaultCenter()
            .addObserver_selector_name_object_suspensionBehavior(
                &observer,
                sel!(sessionLocked:),
                Some(ns_string!("com.apple.screenIsLocked")),
                None,
                NSNotificationSuspensionBehavior::DeliverImmediately,
            );
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserver_selector_name_object(
                &observer,
                sel!(sessionLocked:),
                Some(NSWorkspaceWillSleepNotification),
                None,
            );
    }
    // It stays until the process exits.
    std::mem::forget(observer);
}
